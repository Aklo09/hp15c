//! Saving a program as text and loading it back.
//!
//! The text has one program line per text line, written the way the Owner's Handbook
//! lists programs, followed by a comment with a readable name of the instruction:
//!
//! ```text
//! # HP-15C program: 3 lines, 3 bytes
//! 001-42,21,11  # LBL A
//! 002-   43 11  # x²
//! 003-   43 32  # RTN
//! ```
//!
//! A line that holds the "User" form of STO or RCL of a matrix element (keyed in while
//! USER mode was on, see [`Op::StoUser`]) has `u` in place of the dash, as the
//! calculator displays it:
//!
//! ```text
//! 004u   44 11  # USER STO A
//! ```
//!
//! [`Calculator::save_program`](crate::Calculator::save_program) writes this and
//! [`Calculator::load_program`](crate::Calculator::load_program) reads it. The core does
//! no file I/O; front ends read and write the files.
//!
//! # Reading
//!
//! `#` starts a comment anywhere on a line, and blank lines are ignored. Each remaining
//! line holds an optional line number and the keycodes of one instruction:
//!
//! - The line number is digits followed by `-` or `u`, or three or more digits followed
//!   by whitespace or the end of the line. If it is present it must be the number of the
//!   next line, so a missing or repeated line is caught. A `000-` line without keycodes,
//!   before the first instruction, is skipped.
//! - A `u` before the keycodes, with or without a line number (`004u 44 11`, `u 44 11`),
//!   marks the "User" form. It is allowed only on STO and RCL of a letter A to E or
//!   `(i)`, and without it such a line is the plain form.
//! - Keycodes are separated by commas or whitespace. Each is one or two digits, or `.n`
//!   for the `.` key followed by the digit `n`.
//!
//! The keycodes are turned into keys and fed to a fresh [`Parser`] (with USER mode on
//! for a `u` line), so an abbreviated
//! sequence such as `44 25` (`STO f TAN`, which is `STO I`) reads as it does when typed.
//! The line must produce exactly one programmable instruction, and that instruction's own
//! listing must equal the keycodes, which rejects a line such as `42 11` that would
//! otherwise read as a different instruction. The parser is the only decoder.

use crate::digit::Digit;
use crate::keys::Key;
use crate::listing::{Field, Listing};
use crate::memory::{self, RegKind};
use crate::op::{
    AngleMode, ArithOp, DyadicFn, FlagArg, FormatKind, Label, MonadicFn, Op, RegArg, StatFn,
    Target, Test,
};
use crate::parser::Parser;
use crate::program::BYTES_PER_REGISTER;
use thiserror::Error;

/// An error in the text given to [`Calculator::load_program`](crate::Calculator::load_program).
///
/// The message names the line of the text, for example `line 3: unknown keycode 99`.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("line {line}: {kind}")]
pub struct ProgramTextError {
    /// The line of the text, counting from 1.
    pub line: usize,
    /// What is wrong with it.
    pub kind: ProgramTextErrorKind,
}

/// What is wrong with a line of program text.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ProgramTextErrorKind {
    /// A field is not a keycode of the HP-15C. It holds the field, cut to 20 characters.
    #[error("unknown keycode {0}")]
    UnknownKeycode(String),
    /// The keycodes do not form exactly one complete instruction: there are none, they
    /// stop in the middle of an instruction, or they run on into a second one.
    #[error("the keycodes are not exactly one instruction")]
    NotOneInstruction,
    /// The instruction cannot be stored in a program, such as `←` or `SST`.
    #[error("the instruction cannot be stored in a program")]
    NotProgrammable,
    /// The line is marked `u`, but the instruction is not STO or RCL of a matrix letter A
    /// to E or `(i)`, which are the only ones that have a "User" form.
    #[error("only STO and RCL of A to E or (i) can be marked u")]
    NotUserForm,
    /// The keycodes read as an instruction whose own listing is different, so the line
    /// is not written the way the calculator lists it.
    #[error("the keycodes read as an instruction listed as {listed}")]
    ListingMismatch {
        /// How the instruction that was read is listed.
        listed: String,
    },
    /// The line number is not the number of the next line.
    #[error("the line number is {found}, but the next line is {expected}")]
    WrongLineNumber {
        /// The number of the next line.
        expected: usize,
        /// The number in the text, saturated at `u64::MAX`.
        found: u64,
    },
    /// The program up to this line does not fit in the shared register pool next to the
    /// data registers, the matrix elements and, in complex mode, the complex stack.
    #[error("the program needs {bytes} {} but only {available} are available", if *.bytes == 1 { "byte" } else { "bytes" })]
    DoesNotFit {
        /// The program bytes up to and including this line.
        bytes: usize,
        /// The program bytes the pool can hold with the current data registers, the
        /// matrix elements and, in complex mode, the complex stack.
        available: usize,
    },
}

/// Writes the program lines as text.
pub(crate) fn save(lines: &[Op]) -> String {
    let bytes: usize = lines.iter().map(|op| usize::from(op.bytes())).sum();
    let mut text = format!("# HP-15C program: {} lines, {bytes} bytes\n", lines.len());
    for (i, &op) in lines.iter().enumerate() {
        let listing = op.listing().map(|l| l.to_string()).unwrap_or_default();
        let mark = if op.is_user_form() { 'u' } else { '-' };
        text.push_str(&format!(
            "{:03}{mark}{listing:>8}  # {}\n",
            i + 1,
            mnemonic(op)
        ));
    }
    text
}

/// Reads program text into program lines, checking that they fit with the data
/// registers up to `dd`, `matrix_elements` matrix elements and, if `complex` is true, the
/// complex stack.
pub(crate) fn load(
    text: &str,
    dd: u8,
    complex: bool,
    matrix_elements: usize,
) -> Result<Vec<Op>, ProgramTextError> {
    let available = memory::uncommitted_registers(dd, 0, complex, matrix_elements, 0).unwrap_or(0)
        * BYTES_PER_REGISTER;
    let mut ops: Vec<Op> = Vec::new();
    let mut bytes = 0usize;
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let fail = |kind| ProgramTextError { line, kind };
        let code = raw.split('#').next().unwrap_or_default().trim();
        if code.is_empty() {
            continue;
        }
        let (number, rest) = split_line_number(code);
        let (user, rest) = match rest.trim_start().strip_prefix('u') {
            Some(after) => (true, after),
            None => (false, rest),
        };
        let has_keycodes = rest.split(is_separator).any(|t| !t.is_empty());
        if let Some(found) = number {
            if found == 0 && !has_keycodes && ops.is_empty() {
                continue;
            }
            let expected = ops.len() + 1;
            if usize::try_from(found) != Ok(expected) {
                return Err(fail(ProgramTextErrorKind::WrongLineNumber {
                    expected,
                    found,
                }));
            }
        }
        let op = decode(rest, user).map_err(fail)?;
        bytes += usize::from(op.bytes());
        let program_registers = bytes.div_ceil(BYTES_PER_REGISTER);
        if memory::uncommitted_registers(dd, program_registers, complex, matrix_elements, 0)
            .is_none()
        {
            return Err(fail(ProgramTextErrorKind::DoesNotFit { bytes, available }));
        }
        ops.push(op);
    }
    Ok(ops)
}

fn is_separator(c: char) -> bool {
    c == ',' || c.is_whitespace()
}

/// Splits a leading line number off a line of code (comment removed, trimmed). A `u`
/// after the number stays in the rest.
fn split_line_number(code: &str) -> (Option<u64>, &str) {
    let digits = code.chars().take_while(char::is_ascii_digit).count();
    // The digits are ASCII, so `digits` is also a byte offset.
    let (number, after) = code.split_at(digits);
    // A dash and a `u` together (`001-u`) is no line number: the line is malformed.
    let rest = if digits > 0 && after.starts_with('-') {
        after.get(1..).filter(|r| !r.trim_start().starts_with('u'))
    } else if (digits > 0 && after.starts_with('u'))
        || (digits >= 3 && after.chars().next().is_none_or(char::is_whitespace))
    {
        Some(after)
    } else {
        None
    };
    match rest {
        Some(rest) => (Some(number.parse().unwrap_or(u64::MAX)), rest),
        None => (None, code),
    }
}

/// Decodes the keycode fields of one line into the one instruction they spell, with
/// USER mode on for a line marked `u`.
fn decode(fields_text: &str, user: bool) -> Result<Op, ProgramTextErrorKind> {
    use ProgramTextErrorKind as Kind;
    let mut fields: Vec<Field> = Vec::new();
    let mut keys: Vec<Key> = Vec::new();
    for token in fields_text.split(is_separator).filter(|t| !t.is_empty()) {
        let unknown = || Kind::UnknownKeycode(token.chars().take(20).collect());
        let digit = |c: char| c.to_digit(10).and_then(|d| u8::try_from(d).ok());
        if let Some(after_dot) = token.strip_prefix('.') {
            let mut chars = after_dot.chars();
            let n = match (chars.next().and_then(digit), chars.next()) {
                (Some(n), None) => n,
                _ => return Err(unknown()),
            };
            let key = Key::ALL
                .into_iter()
                .find(|k| k.digit().map(Digit::get) == Some(n));
            keys.extend([Key::Dot].into_iter().chain(key));
            fields.push(Field::Dotted(n));
        } else {
            if token.len() > 2 || !token.chars().all(|c| c.is_ascii_digit()) {
                return Err(unknown());
            }
            let code: u8 = token.parse().map_err(|_| unknown())?;
            let key = Key::ALL
                .into_iter()
                .find(|k| k.keycode() == code)
                .ok_or_else(unknown)?;
            keys.push(key);
            fields.push(Field::Code(code));
        }
        // No instruction has more than three fields; stop before a long line costs time.
        if fields.len() > 3 {
            return Err(Kind::NotOneInstruction);
        }
    }

    let mut parser = Parser::default();
    if user {
        parser.toggle_user();
    }
    let mut ops = keys.into_iter().filter_map(|key| parser.feed(key));
    let (op, extra) = (ops.next(), ops.next());
    let op = match (op, extra) {
        (Some(op), None) if parser.is_idle() => op,
        _ => return Err(Kind::NotOneInstruction),
    };
    let listing = op.listing().ok_or(Kind::NotProgrammable)?;
    if user && !op.is_user_form() {
        return Err(Kind::NotUserForm);
    }
    if listing != Listing::new(&fields) {
        return Err(Kind::ListingMismatch {
            listed: listing.to_string(),
        });
    }
    Ok(op)
}

/// A short readable name of an instruction, using the key labels, such as `LBL A`,
/// `STO + 1`, `x⇄ .3` or `RCL DIM (i)`.
///
/// It is written as a comment after the keycodes and never read back. Instructions that
/// cannot be stored in a program are named too.
pub fn mnemonic(op: Op) -> String {
    match op {
        Op::Digit(d) => d.to_string(),
        Op::DecimalPoint => ".".into(),
        Op::Eex => "EEX".into(),
        Op::Chs => "CHS".into(),
        Op::Backspace => "←".into(),
        Op::Enter => "ENTER".into(),
        Op::Arith(a) => arith(a).into(),
        Op::SwapXY => "x⇄y".into(),
        Op::RollDown => "R↓".into(),
        Op::RollUp => "R↑".into(),
        Op::ClearX => "CLx".into(),
        Op::LastX => "LSTx".into(),
        Op::Sto(r) => format!("STO {}", reg(r)),
        Op::StoArith(a, r) => format!("STO {} {}", arith(a), reg(r)),
        Op::Rcl(r) => format!("RCL {}", reg(r)),
        Op::StoUser(e) => format!("USER STO {}", reg(e.into())),
        Op::RclUser(e) => format!("USER RCL {}", reg(e.into())),
        Op::StoRowCol(e) => format!("STO g {}", reg(e.into())),
        Op::RclRowCol(e) => format!("RCL g {}", reg(e.into())),
        Op::RclArith(a, r) => format!("RCL {} {}", arith(a), reg(r)),
        Op::Monadic(f) => monadic(f).into(),
        Op::Dyadic(DyadicFn::Power) => "yˣ".into(),
        Op::Dyadic(DyadicFn::Permutations) => "Py,x".into(),
        Op::Dyadic(DyadicFn::Combinations) => "Cy,x".into(),
        Op::Percent => "%".into(),
        Op::DeltaPercent => "Δ%".into(),
        Op::ToPolar => "→P".into(),
        Op::ToRect => "→R".into(),
        Op::Pi => "π".into(),
        Op::Random => "RAN#".into(),
        Op::StoRandom => "STO RAN#".into(),
        Op::RclRandom => "RCL RAN#".into(),
        Op::Stat(StatFn::Add) => "Σ+".into(),
        Op::Stat(StatFn::Remove) => "Σ-".into(),
        Op::Stat(StatFn::Clear) => "CLEAR Σ".into(),
        Op::Stat(StatFn::Mean) => "x̄".into(),
        Op::Stat(StatFn::StdDev) => "s".into(),
        Op::Stat(StatFn::LinearRegression) => "L.R.".into(),
        Op::Stat(StatFn::Estimate) => "ŷ,r".into(),
        Op::Stat(StatFn::Recall) => "RCL Σ+".into(),
        Op::ClearReg => "CLEAR REG".into(),
        Op::ClearPrefix => "CLEAR PREFIX".into(),
        Op::Fix(n) => format!("FIX {n}"),
        Op::Sci(n) => format!("SCI {n}"),
        Op::Eng(n) => format!("ENG {n}"),
        Op::SetAngle(AngleMode::Deg) => "DEG".into(),
        Op::SetAngle(AngleMode::Rad) => "RAD".into(),
        Op::SetAngle(AngleMode::Grad) => "GRD".into(),
        Op::Label(l) => format!("LBL {}", label(l)),
        Op::Gto(t) => format!("GTO {}", target(t)),
        Op::Gsb(t) => format!("GSB {}", target(t)),
        Op::Solve(l) => format!("SOLVE {}", label(l)),
        Op::Integrate(l) => format!("∫ {}", label(l)),
        Op::Rtn => "RTN".into(),
        Op::RunStop => "R/S".into(),
        Op::Pause => "PSE".into(),
        Op::Test(t) => test(t),
        Op::SetFlag(f) => format!("SF {}", flag(f)),
        Op::ClearFlag(f) => format!("CF {}", flag(f)),
        Op::TestFlag(f) => format!("F? {}", flag(f)),
        Op::Exchange(r) => format!("x⇄ {}", reg(r)),
        Op::Dse(r) => format!("DSE {}", reg(r)),
        Op::Isg(r) => format!("ISG {}", reg(r)),
        Op::DimRegisters => "DIM (i)".into(),
        Op::RclDim => "RCL DIM (i)".into(),
        Op::DimIndex => "DIM I".into(),
        Op::RclDimIndex => "RCL DIM I".into(),
        Op::DimMatrix(m) => format!("DIM {m}"),
        Op::RclDimMatrix(m) => format!("RCL DIM {m}"),
        Op::RclMatrix(m) => format!("RCL MATRIX {m}"),
        Op::StoMatrix(m) => format!("STO MATRIX {m}"),
        Op::SetResult(m) => format!("RESULT {m}"),
        Op::StoResult => "STO RESULT".into(),
        Op::RclResult => "RCL RESULT".into(),
        Op::Matrix(f) => format!("MATRIX {}", f.digit()),
        Op::IndirectFormat(kind) => format!("{} I", format_kind(kind)),
        Op::GotoLine(n) => format!("GTO CHS {n:03}"),
        Op::ProgramMode => "P/R".into(),
        Op::SingleStep => "SST".into(),
        Op::BackStep => "BST".into(),
        Op::MemoryStatus => "MEM".into(),
        Op::ClearProgram => "CLEAR PRGM".into(),
        Op::UserMode => "USER".into(),
        Op::MakeComplex => "I".into(),
        Op::SwapReIm => "Re⇄Im".into(),
        Op::ShowImaginary => "(i)".into(),
    }
}

fn arith(a: ArithOp) -> &'static str {
    match a {
        ArithOp::Add => "+",
        ArithOp::Sub => "-",
        ArithOp::Mul => "×",
        ArithOp::Div => "÷",
    }
}

fn format_kind(kind: FormatKind) -> &'static str {
    match kind {
        FormatKind::Fix => "FIX",
        FormatKind::Sci => "SCI",
        FormatKind::Eng => "ENG",
    }
}

fn monadic(f: MonadicFn) -> &'static str {
    match f {
        MonadicFn::Sqrt => "√x",
        MonadicFn::Square => "x²",
        MonadicFn::Exp => "eˣ",
        MonadicFn::Ln => "LN",
        MonadicFn::Exp10 => "10ˣ",
        MonadicFn::Log10 => "LOG",
        MonadicFn::Reciprocal => "1/x",
        MonadicFn::Abs => "ABS",
        MonadicFn::Int => "INT",
        MonadicFn::Frac => "FRAC",
        MonadicFn::Round => "RND",
        MonadicFn::Sin => "SIN",
        MonadicFn::Cos => "COS",
        MonadicFn::Tan => "TAN",
        MonadicFn::Asin => "SIN⁻¹",
        MonadicFn::Acos => "COS⁻¹",
        MonadicFn::Atan => "TAN⁻¹",
        MonadicFn::Sinh => "HYP SIN",
        MonadicFn::Cosh => "HYP COS",
        MonadicFn::Tanh => "HYP TAN",
        MonadicFn::Asinh => "HYP⁻¹ SIN",
        MonadicFn::Acosh => "HYP⁻¹ COS",
        MonadicFn::Atanh => "HYP⁻¹ TAN",
        MonadicFn::Factorial => "x!",
        MonadicFn::ToHms => "→H.MS",
        MonadicFn::ToHours => "→H",
        MonadicFn::ToRad => "→RAD",
        MonadicFn::ToDeg => "→DEG",
    }
}

/// `x≤y` and `x=0` have their own keys; the other tests are named by their TEST digit.
fn test(t: Test) -> String {
    let n = match t {
        Test::XLeY => return "x≤y".into(),
        Test::XEqZero => return "x=0".into(),
        Test::XNeZero => 0,
        Test::XGtZero => 1,
        Test::XLtZero => 2,
        Test::XGeZero => 3,
        Test::XLeZero => 4,
        Test::XEqY => 5,
        Test::XNeY => 6,
        Test::XGtY => 7,
        Test::XLtY => 8,
        Test::XGeY => 9,
    };
    format!("TEST {n}")
}

fn label(l: Label) -> String {
    match l.index() {
        n @ 0..=9 => n.to_string(),
        n @ 10..=19 => format!(".{}", n - 10),
        n => "ABCDE"
            .chars()
            .nth(usize::from(n - 20))
            .map_or_else(String::new, String::from),
    }
}

fn target(t: Target) -> String {
    match t {
        Target::Label(l) => label(l),
        Target::Indirect => "I".into(),
    }
}

fn reg(r: RegArg) -> String {
    match r {
        RegArg::Direct(reg) => match reg.kind() {
            RegKind::Numbered(n) => n.to_string(),
            RegKind::Dotted(n) => format!(".{n}"),
            RegKind::Index => "I".into(),
        },
        RegArg::Indirect => "(i)".into(),
        RegArg::Matrix(name) => name.to_string(),
    }
}

fn flag(f: FlagArg) -> String {
    match f {
        FlagArg::Number(n) => n.to_string(),
        FlagArg::Indirect => "I".into(),
    }
}
