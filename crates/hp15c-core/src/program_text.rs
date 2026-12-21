//! Saving a program as text and loading it back.
//!
//! The text format is described in the crate documentation, under "Program text".

use crate::digit::Digit;
use crate::invariant::Invariant;
use crate::keys::Key;
use crate::listing::{Field, Listing};
use crate::memory::PoolUsage;
use crate::op::Op;
use crate::parser::Parser;
use crate::program::BYTES_PER_REGISTER;
use thiserror::Error;

/// The error of reading program text: the line of the text that cannot be read, and why.
///
/// [`Calculator::load_program`](crate::Calculator::load_program) returns it. The message
/// names the line, for example `line 3: unknown keycode 99`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, ProgramTextErrorKind};
///
/// let mut calc = Calculator::new();
/// let error = calc.load_program("43 11\n99").unwrap_err();
/// assert_eq!(error.line, 2);
/// assert_eq!(error.kind, ProgramTextErrorKind::UnknownKeycode("99".to_string()));
/// assert_eq!(error.to_string(), "line 2: unknown keycode 99");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("line {line}: {kind}")]
pub struct ProgramTextError {
    /// The line of the text, counting from 1.
    pub line: usize,
    /// What is wrong with the line.
    pub kind: ProgramTextErrorKind,
}

/// What is wrong with a line of program text.
///
/// The enum is `#[non_exhaustive]`: new kinds can be added without a breaking change, so
/// a `match` on it needs a wildcard arm.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, ProgramTextErrorKind};
///
/// let mut calc = Calculator::new();
/// // The second line is numbered 5, but the next line is 2.
/// let error = calc.load_program("001-43 11\n005-43 32").unwrap_err();
/// match error.kind {
///     ProgramTextErrorKind::WrongLineNumber { expected, found } => {
///         assert_eq!((expected, found), (2, 5));
///     }
///     _ => panic!("another kind of error: {error}"),
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ProgramTextErrorKind {
    /// A field is not a keycode of the HP-15C.
    ///
    /// It holds the field, cut to 20 characters.
    #[error("unknown keycode {0}")]
    UnknownKeycode(String),
    /// The keycodes do not form exactly one complete instruction.
    ///
    /// There are none, they stop in the middle of an instruction, or they run on into a
    /// second one.
    #[error("the keycodes are not exactly one instruction")]
    NotOneInstruction,
    /// The instruction cannot be stored in a program, such as `←` or `SST`.
    #[error("the instruction cannot be stored in a program")]
    NotProgrammable,
    /// The line is marked `u`, but the instruction is not STO or RCL of a matrix letter A
    /// to E or `(i)`, which are the only ones that have a "User" form.
    #[error("only STO and RCL of A to E or (i) can be marked u")]
    NotUserForm,
    /// The keycodes read as an instruction whose own listing is different, so the line is
    /// not written the way the calculator lists it.
    #[error("the keycodes read as an instruction listed as {listed}")]
    ListingMismatch {
        /// How the instruction that was read is listed.
        listed: Listing,
    },
    /// The line number is not the number of the next line.
    #[error("the line number is {found}, but the next line is {expected}")]
    WrongLineNumber {
        /// The number of the next line.
        expected: usize,
        /// The number in the text, saturated at `usize::MAX`.
        found: usize,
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
        let listing = op
            .listing()
            .map(|l| l.to_string())
            .or_invariant(String::new());
        let mark = if op.is_user_form() { 'u' } else { '-' };
        text.push_str(&format!(
            "{:03}{mark}{listing:>8}  # {}\n",
            i + 1,
            comment(op)
        ));
    }
    text
}

/// Returns the comment written after the keycodes of `op`.
///
/// It is the name of `op`, with ASCII `-` for the `−` of [`Op`]'s `Display`.
fn comment(op: Op) -> String {
    op.to_string().replace('−', "-")
}

/// Reads program text into program lines, checking that they fit in the register pool
/// next to everything else that `pool` uses.
///
/// The program registers of `pool` are those of the program that the new one replaces,
/// and do not count.
pub(crate) fn load(text: &str, pool: PoolUsage) -> Result<Vec<Op>, ProgramTextError> {
    let with_program = |program_registers| PoolUsage {
        program_registers,
        ..pool
    };
    let available = with_program(0).free().unwrap_or(0) * BYTES_PER_REGISTER;
    let mut ops: Vec<Op> = Vec::new();
    let mut bytes = 0usize;
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let fail = |kind| ProgramTextError { line, kind };
        let code = raw.split_once('#').map_or(raw, |(code, _)| code).trim();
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
            let found = usize::try_from(found).unwrap_or(usize::MAX);
            if found != expected {
                return Err(fail(ProgramTextErrorKind::WrongLineNumber {
                    expected,
                    found,
                }));
            }
        }
        let op = decode(rest, user).map_err(fail)?;
        bytes += usize::from(op.bytes());
        if with_program(bytes.div_ceil(BYTES_PER_REGISTER))
            .free()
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
            let key = Digit::new(n).map(Key::from_digit);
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
    // A key that cancels a pending instruction would let the line read as the rest of its
    // keys, so a cancellation makes the line more than one instruction.
    let mut ops = Vec::new();
    for key in keys {
        let (op, cancelled) = parser.feed_checked(key);
        if cancelled {
            return Err(Kind::NotOneInstruction);
        }
        ops.extend(op);
    }
    let op = match ops[..] {
        [op] if parser.is_idle() => op,
        _ => return Err(Kind::NotOneInstruction),
    };
    let listing = op.listing().ok_or(Kind::NotProgrammable)?;
    if user && !op.is_user_form() {
        return Err(Kind::NotUserForm);
    }
    if listing != Listing::new(&fields) {
        return Err(Kind::ListingMismatch { listed: listing });
    }
    Ok(op)
}
