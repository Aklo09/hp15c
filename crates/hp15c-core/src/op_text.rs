//! The readable forms of an [`Op`]: its name, the keys that type it, their labels and the
//! keycodes of its program line.
//!
//! The name of a [`Pending`] instruction has a table of its own, written in the same
//! symbols.

use crate::digit::Digit;
use crate::invariant::Invariant;
use crate::keys::Key;
use crate::listing::{Field, Listing};
use crate::matrix::MatrixName;
use crate::memory::RegKind;
use crate::op::{
    AngleMode, ArithOp, DimArg, DyadicFn, ElementArg, FlagArg, FormatArg, FormatKind, Label,
    MatrixFn, MonadicFn, Op, RegArg, StatFn, Target, Test,
};
use crate::pending::Pending;
use std::fmt;

impl fmt::Display for Op {
    /// Writes the name of the instruction: what it does, in the symbols printed on the
    /// keys, such as `LBL .2`, `STO + 1`, `x²`, `SOLVE A` or `RCL MATRIX B`.
    ///
    /// Every instruction has a name, programmable or not. `GTO CHS nnn` shows its line
    /// number as three digits, such as `GTO CHS 005`. A "User" form (see
    /// [`Op::is_user_form`]) starts with `USER`, as in `USER STO A`. Apart from the `g`
    /// of `STO g A` and `RCL g (i)`, the name does not say how the instruction is keyed
    /// in; [`Op::keys`] does.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ArithOp, Digit, Label, MonadicFn, Op, Reg, RegArg};
    ///
    /// let lbl = Op::Label(Label::dotted(Digit::D2));
    /// assert_eq!(lbl.to_string(), "LBL .2");
    ///
    /// let sto_plus = Op::StoArith(ArithOp::Add, RegArg::Direct(Reg::numbered(Digit::D1)));
    /// assert_eq!(sto_plus.to_string(), "STO + 1");
    ///
    /// assert_eq!(Op::Monadic(MonadicFn::Square).to_string(), "x²");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&name(*self))
    }
}

fn name(op: Op) -> String {
    match op {
        Op::Digit(d) => d.to_string(),
        Op::DecimalPoint => ".".into(),
        Op::Eex => "EEX".into(),
        Op::Chs => "CHS".into(),
        Op::Backspace => "←".into(),
        Op::Enter => "ENTER".into(),
        Op::Arith(a) => a.to_string(),
        Op::SwapXY => "x⇄y".into(),
        Op::RollDown => "R↓".into(),
        Op::RollUp => "R↑".into(),
        Op::ClearX => "CLx".into(),
        Op::LastX => "LSTx".into(),
        Op::Sto(r) => format!("STO {r}"),
        Op::StoArith(a, r) => format!("STO {a} {r}"),
        Op::Rcl(r) => format!("RCL {r}"),
        Op::StoUser(e) => format!("USER STO {e}"),
        Op::RclUser(e) => format!("USER RCL {e}"),
        Op::StoRowCol(e) => format!("STO g {e}"),
        Op::RclRowCol(e) => format!("RCL g {e}"),
        Op::RclArith(a, r) => format!("RCL {a} {r}"),
        Op::Monadic(f) => f.to_string(),
        Op::Dyadic(f) => f.to_string(),
        Op::Percent => "%".into(),
        Op::DeltaPercent => "Δ%".into(),
        Op::ToPolar => "→P".into(),
        Op::ToRect => "→R".into(),
        Op::Pi => "π".into(),
        Op::Random => "RAN#".into(),
        Op::StoRandom => "STO RAN#".into(),
        Op::RclRandom => "RCL RAN#".into(),
        Op::Stat(StatFn::Add) => "Σ+".into(),
        Op::Stat(StatFn::Remove) => "Σ−".into(),
        Op::Stat(StatFn::Clear) => "CLEAR Σ".into(),
        Op::Stat(StatFn::Mean) => "x̄".into(),
        Op::Stat(StatFn::StdDev) => "s".into(),
        Op::Stat(StatFn::LinearRegression) => "L.R.".into(),
        Op::Stat(StatFn::Estimate) => "ŷ,r".into(),
        Op::Stat(StatFn::Recall) => "RCL Σ+".into(),
        Op::ClearReg => "CLEAR REG".into(),
        Op::ClearPrefix => "CLEAR PREFIX".into(),
        Op::Format(kind, arg) => format!("{kind} {arg}"),
        Op::SetAngle(AngleMode::Deg) => "DEG".into(),
        Op::SetAngle(AngleMode::Rad) => "RAD".into(),
        Op::SetAngle(AngleMode::Grad) => "GRD".into(),
        Op::Label(l) => format!("LBL {l}"),
        Op::Gto(t) => format!("GTO {t}"),
        Op::Gsb(t) => format!("GSB {t}"),
        Op::Solve(l) => format!("SOLVE {l}"),
        Op::Integrate(l) => format!("∫ {l}"),
        Op::Rtn => "RTN".into(),
        Op::RunStop => "R/S".into(),
        Op::Pause => "PSE".into(),
        Op::Test(t) => t.to_string(),
        Op::SetFlag(f) => format!("SF {f}"),
        Op::ClearFlag(f) => format!("CF {f}"),
        Op::TestFlag(f) => format!("F? {f}"),
        Op::Exchange(r) => format!("x⇄ {r}"),
        Op::Dse(r) => format!("DSE {r}"),
        Op::Isg(r) => format!("ISG {r}"),
        Op::Dim(a) => format!("DIM {a}"),
        Op::RclDim(a) => format!("RCL DIM {a}"),
        Op::RclMatrix(m) => format!("RCL MATRIX {m}"),
        Op::StoMatrix(m) => format!("STO MATRIX {m}"),
        Op::SetResult(m) => format!("RESULT {m}"),
        Op::StoResult => "STO RESULT".into(),
        Op::RclResult => "RCL RESULT".into(),
        Op::Matrix(f) => format!("MATRIX {}", f.digit()),
        Op::GotoLine(n) => format!("GTO CHS {n}"),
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

impl fmt::Display for Pending {
    /// Writes the instruction and the argument keys typed so far, in the same symbols
    /// as [`Op`]'s `Display`, such as `STO`, `STO + .`, `RCL g`, `HYP⁻¹`, `GTO CHS 01`
    /// or `∫`.
    ///
    /// The name is the start of the name of the instruction its argument completes:
    /// `STO + .` becomes `STO + .3`, and `GTO CHS 01` becomes `GTO CHS 012`. Like
    /// [`Op`]'s, and apart from the `g` of `STO g` and `RCL g`, it does not say how the
    /// instruction was keyed in, so `f GTO` is shown by what it waits for (`HYP`).
    /// `GTO f` still shows `GTO`; the following `SIN` cancels the `GTO` and starts `DIM`,
    /// which then shows as `DIM`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("STO + .")?;
    /// assert_eq!(calc.pending().map(|p| p.to_string()), Some("STO + .".to_owned()));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&pending_name(*self))
    }
}

fn pending_name(p: Pending) -> String {
    /// Returns `name`, followed by ` .` when a `.` was typed.
    fn dotted(name: &str, dot: bool) -> String {
        if dot {
            format!("{name} .")
        } else {
            name.to_owned()
        }
    }
    /// Returns `name`, followed by the operator typed and by ` .` when a `.` was typed.
    fn memory(name: &str, op: Option<ArithOp>, dot: bool) -> String {
        match op {
            Some(a) => dotted(&format!("{name} {a}"), dot),
            None => dotted(name, dot),
        }
    }
    match p {
        Pending::Store { arith, dot } => memory("STO", arith, dot),
        Pending::Recall { arith, dot } => memory("RCL", arith, dot),
        Pending::StoreRowCol => "STO g".into(),
        Pending::RecallRowCol => "RCL g".into(),
        Pending::StoreMatrix => "STO MATRIX".into(),
        Pending::RecallMatrix => "RCL MATRIX".into(),
        Pending::Dim => "DIM".into(),
        Pending::RecallDim => "RCL DIM".into(),
        Pending::Matrix => "MATRIX".into(),
        Pending::Result => "RESULT".into(),
        Pending::Hyp => "HYP".into(),
        Pending::HypInverse => "HYP⁻¹".into(),
        Pending::Notation(kind) => kind.to_string(),
        Pending::Goto { dot } => dotted("GTO", dot),
        Pending::Gosub { dot } => dotted("GSB", dot),
        Pending::GotoLine(line) => {
            let mut text = String::from("GTO CHS");
            if !line.digits().is_empty() {
                text.push(' ');
                for digit in line.digits() {
                    text.push_str(&digit.to_string());
                }
            }
            text
        }
        Pending::Label { dot } => dotted("LBL", dot),
        Pending::Solve { dot } => dotted("SOLVE", dot),
        Pending::Integrate { dot } => dotted("∫", dot),
        Pending::Test => "TEST".into(),
        Pending::SetFlag => "SF".into(),
        Pending::ClearFlag => "CF".into(),
        Pending::IsFlagSet => "F?".into(),
        Pending::Exchange { dot } => dotted("x⇄", dot),
        Pending::Dse { dot } => dotted("DSE", dot),
        Pending::Isg { dot } => dotted("ISG", dot),
    }
}

impl fmt::Display for ArithOp {
    /// Writes the symbol on the key: `+`, `−`, `×` or `÷`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::ArithOp;
    ///
    /// assert_eq!(ArithOp::Div.to_string(), "÷");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            ArithOp::Add => "+",
            ArithOp::Sub => "−",
            ArithOp::Mul => "×",
            ArithOp::Div => "÷",
        })
    }
}

impl fmt::Display for FormatKind {
    /// Writes `FIX`, `SCI` or `ENG`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::FormatKind;
    ///
    /// assert_eq!(FormatKind::Sci.to_string(), "SCI");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            FormatKind::Fix => "FIX",
            FormatKind::Sci => "SCI",
            FormatKind::Eng => "ENG",
        })
    }
}

impl fmt::Display for MonadicFn {
    /// Writes the name of the function in the symbols printed on the keys, such as `√x`,
    /// `1/x`, `SIN⁻¹` or `HYP⁻¹ SIN`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::MonadicFn;
    ///
    /// assert_eq!(MonadicFn::Square.to_string(), "x²");
    /// assert_eq!(MonadicFn::Asinh.to_string(), "HYP⁻¹ SIN");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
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
        })
    }
}

impl fmt::Display for DyadicFn {
    /// Writes `yˣ`, `Py,x` or `Cy,x`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::DyadicFn;
    ///
    /// assert_eq!(DyadicFn::Permutations.to_string(), "Py,x");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            DyadicFn::Power => "yˣ",
            DyadicFn::Permutations => "Py,x",
            DyadicFn::Combinations => "Cy,x",
        })
    }
}

impl fmt::Display for Test {
    /// Writes the name of the comparison.
    ///
    /// `x≤y` and `x=0` have their own keys; the others are named by their TEST digit, as
    /// in `TEST 3`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Test;
    ///
    /// assert_eq!(Test::XLeY.to_string(), "x≤y");
    /// assert_eq!(Test::XGtZero.to_string(), "TEST 1");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.digit() {
            Some(d) => f.pad(&format!("TEST {d}")),
            None if *self == Test::XLeY => f.pad("x≤y"),
            None => f.pad("x=0"),
        }
    }
}

impl fmt::Display for Label {
    /// Writes the label as keyed: `0` to `9`, `.0` to `.9`, or `A` to `E`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label};
    ///
    /// assert_eq!(Label::numbered(Digit::D4).to_string(), "4");
    /// assert_eq!(Label::dotted(Digit::D2).to_string(), ".2");
    /// assert_eq!(Label::B.to_string(), "B");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.index() {
            n @ 0..=9 => f.pad(&n.to_string()),
            n @ 10..=19 => f.pad(&format!(".{}", n - 10)),
            n => f.pad(
                &"ABCDE"
                    .chars()
                    .nth(usize::from(n - 20))
                    .or_invariant('A')
                    .to_string(),
            ),
        }
    }
}

impl fmt::Display for Target {
    /// Writes the operand of `GTO` and `GSB`: the label as keyed, or `I`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label, Target};
    ///
    /// assert_eq!(Target::Label(Label::dotted(Digit::D2)).to_string(), ".2");
    /// assert_eq!(Target::Indirect.to_string(), "I");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::Label(l) => fmt::Display::fmt(l, f),
            Target::Indirect => f.pad("I"),
        }
    }
}

impl fmt::Display for RegArg {
    /// Writes the register operand as it is keyed: `3` for R3, `.3` for R.3, `I`, `(i)`
    /// for the register I points to, or the matrix letter `A`. [`Reg`](crate::Reg)'s own
    /// `Display` writes `R3` instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, MatrixName, Reg, RegArg};
    ///
    /// assert_eq!(RegArg::Direct(Reg::numbered(Digit::D3)).to_string(), "3");
    /// assert_eq!(RegArg::Direct(Reg::dotted(Digit::D3)).to_string(), ".3");
    /// assert_eq!(RegArg::Direct(Reg::I).to_string(), "I");
    /// assert_eq!(RegArg::Indirect.to_string(), "(i)");
    /// assert_eq!(RegArg::Matrix(MatrixName::A).to_string(), "A");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegArg::Direct(reg) => match reg.kind() {
                RegKind::Numbered(n) => f.pad(&n.to_string()),
                RegKind::Dotted(n) => f.pad(&format!(".{n}")),
                RegKind::Index => f.pad("I"),
            },
            RegArg::Indirect => f.pad("(i)"),
            RegArg::Matrix(name) => f.pad(&name.to_string()),
        }
    }
}

impl fmt::Display for ElementArg {
    /// Writes the matrix operand as it is keyed, the same way as [`RegArg`]: `A` to
    /// `E`, or `(i)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ElementArg, MatrixName};
    ///
    /// assert_eq!(ElementArg::Matrix(MatrixName::C).to_string(), "C");
    /// assert_eq!(ElementArg::Indirect.to_string(), "(i)");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&RegArg::from(*self), f)
    }
}

impl fmt::Display for FlagArg {
    /// Writes the flag operand as it is keyed: the flag number, or `I`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, FlagArg};
    ///
    /// assert_eq!(FlagArg::Number(Digit::D3).to_string(), "3");
    /// assert_eq!(FlagArg::Indirect.to_string(), "I");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FlagArg::Number(n) => f.pad(&n.to_string()),
            FlagArg::Indirect => f.pad("I"),
        }
    }
}

impl fmt::Display for FormatArg {
    /// Writes the digit-count operand as it is keyed: the digit, or `I`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, FormatArg};
    ///
    /// assert_eq!(FormatArg::Number(Digit::D4).to_string(), "4");
    /// assert_eq!(FormatArg::Indirect.to_string(), "I");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatArg::Number(n) => f.pad(&n.to_string()),
            FormatArg::Indirect => f.pad("I"),
        }
    }
}

impl fmt::Display for DimArg {
    /// Writes the `DIM` operand as it is keyed: `(i)`, `I` or the matrix letter.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{DimArg, MatrixName};
    ///
    /// assert_eq!(DimArg::Registers.to_string(), "(i)");
    /// assert_eq!(DimArg::Indirect.to_string(), "I");
    /// assert_eq!(DimArg::Matrix(MatrixName::A).to_string(), "A");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DimArg::Registers => f.pad("(i)"),
            DimArg::Indirect => f.pad("I"),
            DimArg::Matrix(m) => f.pad(&m.to_string()),
        }
    }
}

impl Op {
    /// Returns the physical keys that key in this instruction, in the order they are
    /// pressed.
    ///
    /// The sequence is the shortest one: it leaves out the optional `f` that the
    /// calculator accepts before TAN, COS, SIN, ENTER and the A to E keys after an
    /// instruction that waits for its argument, and before CHS (MATRIX) and EEX (RESULT)
    /// after a plain `STO` or `RCL`. `STO I` is `STO TAN`, `GTO A` is `GTO √x`, and
    /// `DIM (i)` is `f SIN COS`.
    ///
    /// The keys are those pressed with USER mode off, except for a "User" form
    /// ([`Op::is_user_form`]), whose keys are those pressed with USER mode on. Both
    /// forms of `STO A` press `STO √x`; USER mode alone tells them apart. Every
    /// instruction has keys, programmable or not.
    ///
    /// Feeding the keys to the calculator gives back exactly this instruction.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Key, Label, MonadicFn, Op};
    ///
    /// let lbl = Op::Label(Label::dotted(Digit::D2));
    /// assert_eq!(lbl.keys(), [Key::F, Key::Sst, Key::Dot, Key::D2]);
    /// assert_eq!(Op::Monadic(MonadicFn::Square).keys(), [Key::G, Key::Sqrt]);
    /// ```
    pub fn keys(self) -> Vec<Key> {
        steps(self).into_iter().map(|(key, _)| key).collect()
    }

    /// Returns the label that each key of [`Op::keys`] carries in the position it is
    /// pressed in.
    ///
    /// A key has up to three labels, and each entry is the one that applies after the
    /// keys before it: `g` then the √x key reads `x²`, `f` then the SST key reads `LBL`, and
    /// the CHS key reads `MATRIX` after `RCL` but `CHS` after `GTO`. The labels use the
    /// symbols on the calculator (`√x`, `÷`, `−`, `x⇄y`, `Σ+`, `x̄`, `SIN⁻¹`), and the
    /// prefixes are `f` and `g`. A digit key reads as its digit, and a letter key after
    /// an instruction that takes a label or matrix reads `A` to `E`.
    ///
    /// The Owner's Handbook prints its keystrokes the same way, so joining the labels
    /// with spaces gives its keystroke column. They agree with [`Op`]'s `Display`
    /// wherever both name the same thing; the one difference is `∫`, which the key
    /// prints as `∫ˣᵧ`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label, MatrixName, MonadicFn, Op};
    ///
    /// let lbl = Op::Label(Label::dotted(Digit::D2));
    /// assert_eq!(lbl.key_labels(), ["f", "LBL", ".", "2"]);
    /// assert_eq!(Op::Monadic(MonadicFn::Square).key_labels(), ["g", "x²"]);
    /// assert_eq!(
    ///     Op::RclMatrix(MatrixName::B).key_labels(),
    ///     ["RCL", "MATRIX", "B"]
    /// );
    /// ```
    pub fn key_labels(self) -> Vec<&'static str> {
        steps(self).into_iter().map(|(_, label)| label).collect()
    }

    /// Returns the keycodes of this instruction as a program line, or `None` if it cannot
    /// be stored in a program (see [`Op::is_programmable`]).
    ///
    /// The codes are those of the keys of [`Op::keys`]. A point followed by a digit key
    /// is one dotted field, so `LBL .2` is `42,21,.2`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Label, Op};
    ///
    /// let lbl_a = Op::Label(Label::A);
    /// assert_eq!(lbl_a.listing().map(|l| l.to_string()), Some("42,21,11".to_owned()));
    /// assert!(Op::ProgramMode.listing().is_none());
    /// ```
    pub fn listing(self) -> Option<Listing> {
        if !self.is_programmable() {
            return None;
        }
        let mut fields = Vec::new();
        let mut keys = self.keys().into_iter().peekable();
        while let Some(key) = keys.next() {
            let dotted = match (key, keys.peek().and_then(|next| next.digit())) {
                (Key::Dot, Some(n)) => Some(n),
                _ => None,
            };
            fields.push(match dotted {
                Some(n) => {
                    keys.next();
                    Field::Dotted(n.get())
                }
                None => Field::Code(key.keycode()),
            });
        }
        Some(Listing::new(&fields))
    }
}

/// A key and the label it reads in its position.
type Step = (Key, &'static str);

/// The labels of the letter keys as an argument, in the order of [`MatrixName::ALL`].
const LETTERS: [&str; 5] = ["A", "B", "C", "D", "E"];

/// Returns the label of `key` with no prefix before it.
fn primary(key: Key) -> &'static str {
    key.labels().primary
}

/// Returns the label of `key` after `f`, the gold label above it.
///
/// The top-row keys, whose A to E labels the parser makes optional, and ON, `f` and `g`
/// read as their primary label. The four CLEAR keys read the bracket label and their
/// own, as `CLEAR Σ`.
fn gold(key: Key) -> &'static str {
    match key {
        Key::Gsb => CLEAR_SIGMA,
        Key::RollDown => CLEAR_PRGM,
        Key::SwapXY => CLEAR_REG,
        Key::Backspace => CLEAR_PREFIX,
        Key::Sqrt | Key::Ex | Key::TenX | Key::Yx | Key::Reciprocal => primary(key),
        _ => key.labels().gold.unwrap_or_else(|| primary(key)),
    }
}

/// Returns the label of `key` after `g`, the blue label below it.
///
/// ON, `f` and `g` read as their primary label.
fn blue(key: Key) -> &'static str {
    key.labels().blue.unwrap_or_else(|| primary(key))
}

/// The gold names of the four CLEAR keys. Each is the key's bracket label, a space and
/// its own gold label; a test checks it against [`Key::labels`].
const CLEAR_SIGMA: &str = "CLEAR Σ";
const CLEAR_PRGM: &str = "CLEAR PRGM";
const CLEAR_REG: &str = "CLEAR REG";
const CLEAR_PREFIX: &str = "CLEAR PREFIX";

/// The keys of one instruction and their labels, built key by key.
struct Steps(Vec<Step>);

impl Steps {
    fn new() -> Steps {
        Steps(Vec::new())
    }

    /// Adds a key read by its own label.
    fn key(mut self, key: Key) -> Steps {
        self.0.push((key, primary(key)));
        self
    }

    /// Adds a key that reads `label` in this position, such as CHS reading `MATRIX` after
    /// `STO`.
    fn named(mut self, key: Key, label: &'static str) -> Steps {
        self.0.push((key, label));
        self
    }

    /// Adds `f`, then a key read by its gold label.
    fn gold(mut self, key: Key) -> Steps {
        self.0.push((Key::F, "f"));
        self.0.push((key, gold(key)));
        self
    }

    /// Adds `g`, then a key read by its blue label.
    fn blue(mut self, key: Key) -> Steps {
        self.0.push((Key::G, "g"));
        self.0.push((key, blue(key)));
        self
    }

    /// Adds a digit key, read as its digit.
    fn digit(mut self, n: Digit) -> Steps {
        let key = Key::from_digit(n);
        self.0.push((key, primary(key)));
        self
    }

    /// Adds the letter key of a matrix, read as `A` to `E`.
    fn matrix(mut self, name: MatrixName) -> Steps {
        let label = LETTERS.get(name.index()).copied().or_invariant("A");
        self.0.push((name.key(), label));
        self
    }

    fn arith(self, a: ArithOp) -> Steps {
        self.key(a.key())
    }

    /// Adds the `n` of `.n`: the point, then the digit.
    fn dotted(self, n: Digit) -> Steps {
        self.key(Key::Dot).digit(n)
    }

    /// Adds the register argument of STO, RCL, `x⇄`, DSE and ISG.
    fn reg(self, arg: RegArg) -> Steps {
        match arg {
            RegArg::Direct(reg) => match reg.kind() {
                RegKind::Numbered(n) => self.digit(n),
                RegKind::Dotted(n) => self.dotted(n),
                RegKind::Index => self.named(Key::Tan, "I"),
            },
            RegArg::Indirect => self.named(Key::Cos, "(i)"),
            RegArg::Matrix(name) => self.matrix(name),
        }
    }

    /// Adds the matrix argument of the row and column forms: a letter or `(i)`.
    fn element(self, arg: ElementArg) -> Steps {
        self.reg(arg.into())
    }

    fn label(self, label: Label) -> Steps {
        match label.index() {
            n @ 0..=9 => self.digit(Digit::new(n).or_invariant(Digit::D0)),
            n @ 10..=19 => self.dotted(Digit::new(n - 10).or_invariant(Digit::D0)),
            n => {
                self.matrix(MatrixName::from_index(usize::from(n - 20)).or_invariant(MatrixName::A))
            }
        }
    }

    fn target(self, target: Target) -> Steps {
        match target {
            Target::Label(label) => self.label(label),
            Target::Indirect => self.named(Key::Tan, "I"),
        }
    }

    fn format_arg(self, arg: FormatArg) -> Steps {
        match arg {
            FormatArg::Number(n) => self.digit(n),
            FormatArg::Indirect => self.named(Key::Tan, "I"),
        }
    }

    fn dim_arg(self, arg: DimArg) -> Steps {
        match arg {
            DimArg::Registers => self.named(Key::Cos, "(i)"),
            DimArg::Indirect => self.named(Key::Tan, "I"),
            DimArg::Matrix(m) => self.matrix(m),
        }
    }

    fn flag(self, flag: FlagArg) -> Steps {
        match flag {
            FlagArg::Number(n) => self.digit(n),
            FlagArg::Indirect => self.named(Key::Tan, "I"),
        }
    }
}

/// Returns the keys and labels of an instruction.
///
/// [`Op::keys`] and [`Op::key_labels`] split them, so they always have the same length.
fn steps(op: Op) -> Vec<Step> {
    let s = Steps::new();
    let s = match op {
        Op::Digit(d) => s.digit(d),
        Op::DecimalPoint => s.key(Key::Dot),
        Op::Eex => s.key(Key::Eex),
        Op::Chs => s.key(Key::Chs),
        Op::Backspace => s.key(Key::Backspace),
        Op::Enter => s.key(Key::Enter),
        Op::Arith(a) => s.arith(a),
        Op::SwapXY => s.key(Key::SwapXY),
        Op::RollDown => s.key(Key::RollDown),
        Op::RollUp => s.blue(Key::RollDown),
        Op::ClearX => s.blue(Key::Backspace),
        Op::LastX => s.blue(Key::Enter),
        Op::Sto(r) => s.key(Key::Sto).reg(r),
        Op::StoArith(a, r) => s.key(Key::Sto).arith(a).reg(r),
        Op::Rcl(r) => s.key(Key::Rcl).reg(r),
        Op::RclArith(a, r) => s.key(Key::Rcl).arith(a).reg(r),
        Op::StoUser(e) => s.key(Key::Sto).element(e),
        Op::RclUser(e) => s.key(Key::Rcl).element(e),
        Op::StoRowCol(e) => s.key(Key::Sto).key(Key::G).element(e),
        Op::RclRowCol(e) => s.key(Key::Rcl).key(Key::G).element(e),
        Op::Monadic(f) => monadic_steps(s, f),
        Op::Dyadic(DyadicFn::Power) => s.key(Key::Yx),
        Op::Dyadic(DyadicFn::Permutations) => s.gold(Key::Add),
        Op::Dyadic(DyadicFn::Combinations) => s.blue(Key::Add),
        Op::Percent => s.blue(Key::Yx),
        Op::DeltaPercent => s.blue(Key::Reciprocal),
        Op::ToPolar => s.blue(Key::D1),
        Op::ToRect => s.gold(Key::D1),
        Op::Pi => s.blue(Key::Eex),
        Op::Random => s.gold(Key::Enter),
        Op::StoRandom => s.key(Key::Sto).named(Key::Enter, "RAN#"),
        Op::RclRandom => s.key(Key::Rcl).named(Key::Enter, "RAN#"),
        Op::Stat(StatFn::Add) => s.key(Key::SigmaPlus),
        Op::Stat(StatFn::Remove) => s.blue(Key::SigmaPlus),
        Op::Stat(StatFn::Clear) => s.gold(Key::Gsb),
        Op::Stat(StatFn::Mean) => s.blue(Key::D0),
        Op::Stat(StatFn::StdDev) => s.blue(Key::Dot),
        Op::Stat(StatFn::LinearRegression) => s.gold(Key::SigmaPlus),
        Op::Stat(StatFn::Estimate) => s.gold(Key::Dot),
        Op::Stat(StatFn::Recall) => s.key(Key::Rcl).key(Key::SigmaPlus),
        Op::ClearReg => s.gold(Key::SwapXY),
        Op::ClearPrefix => s.gold(Key::Backspace),
        Op::Format(kind, arg) => s.gold(kind.key()).format_arg(arg),
        Op::SetAngle(AngleMode::Deg) => s.blue(Key::D7),
        Op::SetAngle(AngleMode::Rad) => s.blue(Key::D8),
        Op::SetAngle(AngleMode::Grad) => s.blue(Key::D9),
        Op::Label(l) => s.gold(Key::Sst).label(l),
        Op::Gto(t) => s.key(Key::Gto).target(t),
        Op::Gsb(t) => s.key(Key::Gsb).target(t),
        Op::Solve(l) => s.gold(Key::Divide).label(l),
        Op::Integrate(l) => s.gold(Key::Multiply).label(l),
        Op::Rtn => s.blue(Key::Gsb),
        Op::RunStop => s.key(Key::RunStop),
        Op::Pause => s.gold(Key::RunStop),
        Op::Test(t) => match t.digit() {
            Some(d) => s.blue(Key::Subtract).digit(d),
            None if t == Test::XLeY => s.blue(Key::Divide),
            None => s.blue(Key::Multiply),
        },
        Op::SetFlag(f) => s.blue(Key::D4).flag(f),
        Op::ClearFlag(f) => s.blue(Key::D5).flag(f),
        Op::TestFlag(f) => s.blue(Key::D6).flag(f),
        Op::Exchange(r) => s.gold(Key::D4).reg(r),
        Op::Dse(r) => s.gold(Key::D5).reg(r),
        Op::Isg(r) => s.gold(Key::D6).reg(r),
        Op::Dim(a) => s.gold(Key::Sin).dim_arg(a),
        Op::RclDim(a) => s.key(Key::Rcl).named(Key::Sin, "DIM").dim_arg(a),
        Op::RclMatrix(m) => s.key(Key::Rcl).named(Key::Chs, "MATRIX").matrix(m),
        Op::StoMatrix(m) => s.key(Key::Sto).named(Key::Chs, "MATRIX").matrix(m),
        Op::SetResult(m) => s.gold(Key::Eex).matrix(m),
        Op::StoResult => s.key(Key::Sto).named(Key::Eex, "RESULT"),
        Op::RclResult => s.key(Key::Rcl).named(Key::Eex, "RESULT"),
        Op::Matrix(f) => s.gold(Key::Chs).digit(MatrixFn::digit(f)),
        Op::GotoLine(n) => {
            let [hundreds, tens, units] = n.digits();
            s.key(Key::Gto)
                .key(Key::Chs)
                .digit(hundreds)
                .digit(tens)
                .digit(units)
        }
        Op::ProgramMode => s.blue(Key::RunStop),
        Op::SingleStep => s.key(Key::Sst),
        Op::BackStep => s.blue(Key::Sst),
        Op::MemoryStatus => s.blue(Key::Rcl),
        Op::ClearProgram => s.gold(Key::RollDown),
        Op::UserMode => s.gold(Key::Rcl),
        Op::MakeComplex => s.gold(Key::Tan),
        Op::SwapReIm => s.gold(Key::Subtract),
        Op::ShowImaginary => s.gold(Key::Cos),
    };
    s.0
}

/// Adds the keys of a function of X.
fn monadic_steps(s: Steps, f: MonadicFn) -> Steps {
    match f {
        MonadicFn::Sqrt => s.key(Key::Sqrt),
        MonadicFn::Square => s.blue(Key::Sqrt),
        MonadicFn::Exp => s.key(Key::Ex),
        MonadicFn::Ln => s.blue(Key::Ex),
        MonadicFn::Exp10 => s.key(Key::TenX),
        MonadicFn::Log10 => s.blue(Key::TenX),
        MonadicFn::Reciprocal => s.key(Key::Reciprocal),
        MonadicFn::Abs => s.blue(Key::Chs),
        MonadicFn::Int => s.blue(Key::Sto),
        MonadicFn::Frac => s.gold(Key::Sto),
        MonadicFn::Round => s.blue(Key::SwapXY),
        MonadicFn::Sin => s.key(Key::Sin),
        MonadicFn::Cos => s.key(Key::Cos),
        MonadicFn::Tan => s.key(Key::Tan),
        MonadicFn::Asin => s.blue(Key::Sin),
        MonadicFn::Acos => s.blue(Key::Cos),
        MonadicFn::Atan => s.blue(Key::Tan),
        MonadicFn::Sinh => s.gold(Key::Gto).key(Key::Sin),
        MonadicFn::Cosh => s.gold(Key::Gto).key(Key::Cos),
        MonadicFn::Tanh => s.gold(Key::Gto).key(Key::Tan),
        MonadicFn::Asinh => s.blue(Key::Gto).key(Key::Sin),
        MonadicFn::Acosh => s.blue(Key::Gto).key(Key::Cos),
        MonadicFn::Atanh => s.blue(Key::Gto).key(Key::Tan),
        MonadicFn::Factorial => s.gold(Key::D0),
        MonadicFn::ToHms => s.gold(Key::D2),
        MonadicFn::ToHours => s.blue(Key::D2),
        MonadicFn::ToRad => s.gold(Key::D3),
        MonadicFn::ToDeg => s.blue(Key::D3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Reg;
    use crate::op::LineNumber;
    use crate::parser::Parser;

    #[test]
    fn operand_types_write_their_names() {
        let names = |items: &[String]| items.join(" ");
        assert_eq!(
            names(&[
                ArithOp::Add.to_string(),
                ArithOp::Sub.to_string(),
                ArithOp::Mul.to_string(),
                ArithOp::Div.to_string(),
            ]),
            "+ − × ÷"
        );
        assert_eq!(
            names(&[
                FormatKind::Fix.to_string(),
                FormatKind::Sci.to_string(),
                FormatKind::Eng.to_string(),
            ]),
            "FIX SCI ENG"
        );
        assert_eq!(
            names(&[
                DyadicFn::Power.to_string(),
                DyadicFn::Permutations.to_string(),
                DyadicFn::Combinations.to_string(),
            ]),
            "yˣ Py,x Cy,x"
        );
        assert_eq!(Test::XLeY.to_string(), "x≤y");
        assert_eq!(Test::XEqZero.to_string(), "x=0");
        assert_eq!(Test::XNeZero.to_string(), "TEST 0");
        assert_eq!(Test::XGtZero.to_string(), "TEST 1");
        assert_eq!(Test::XLtY.to_string(), "TEST 8");
        assert_eq!(Test::XEqY.to_string(), "TEST 5");
        let labels: Vec<String> = (0..25)
            .map(|n| Label::from_index(n).unwrap().to_string())
            .collect();
        assert_eq!(
            labels.join(" "),
            "0 1 2 3 4 5 6 7 8 9 .0 .1 .2 .3 .4 .5 .6 .7 .8 .9 A B C D E"
        );
        assert_eq!(Target::Label(Label::dotted(Digit::D7)).to_string(), ".7");
        assert_eq!(Target::Indirect.to_string(), "I");
        let reg = |r: Reg| RegArg::Direct(r).to_string();
        assert_eq!(reg(Reg::numbered(Digit::D3)), "3");
        assert_eq!(reg(Reg::dotted(Digit::D3)), ".3");
        assert_eq!(reg(Reg::I), "I");
        assert_eq!(RegArg::Indirect.to_string(), "(i)");
        assert_eq!(RegArg::Matrix(MatrixName::A).to_string(), "A");
        assert_eq!(ElementArg::Matrix(MatrixName::E).to_string(), "E");
        assert_eq!(ElementArg::Indirect.to_string(), "(i)");
        assert_eq!(FlagArg::Number(Digit::D3).to_string(), "3");
        assert_eq!(FlagArg::Indirect.to_string(), "I");
        assert_eq!(FormatArg::Number(Digit::D4).to_string(), "4");
        assert_eq!(FormatArg::Indirect.to_string(), "I");
        assert_eq!(DimArg::Registers.to_string(), "(i)");
        assert_eq!(DimArg::Indirect.to_string(), "I");
        assert_eq!(DimArg::Matrix(MatrixName::A).to_string(), "A");
    }

    #[test]
    fn monadic_names_use_the_key_symbols() {
        use MonadicFn::*;
        let all = [
            (Sqrt, "√x"),
            (Square, "x²"),
            (Exp, "eˣ"),
            (Ln, "LN"),
            (Exp10, "10ˣ"),
            (Log10, "LOG"),
            (Reciprocal, "1/x"),
            (Abs, "ABS"),
            (Int, "INT"),
            (Frac, "FRAC"),
            (Round, "RND"),
            (Sin, "SIN"),
            (Cos, "COS"),
            (Tan, "TAN"),
            (Asin, "SIN⁻¹"),
            (Acos, "COS⁻¹"),
            (Atan, "TAN⁻¹"),
            (Sinh, "HYP SIN"),
            (Cosh, "HYP COS"),
            (Tanh, "HYP TAN"),
            (Asinh, "HYP⁻¹ SIN"),
            (Acosh, "HYP⁻¹ COS"),
            (Atanh, "HYP⁻¹ TAN"),
            (Factorial, "x!"),
            (ToHms, "→H.MS"),
            (ToHours, "→H"),
            (ToRad, "→RAD"),
            (ToDeg, "→DEG"),
        ];
        for (f, name) in all {
            assert_eq!(f.to_string(), name);
        }
    }

    #[test]
    fn fixed_names_honor_width_and_alignment() {
        assert_eq!(format!("[{:>3}]", ArithOp::Mul), "[  ×]");
        assert_eq!(format!("[{:<4}]", FormatKind::Sci), "[SCI ]");
        assert_eq!(format!("[{:^7}]", DyadicFn::Power), "[  yˣ   ]");
        assert_eq!(format!("[{:6}]", MonadicFn::Ln), "[LN    ]");
        assert_eq!(format!("[{:>8}]", Test::XGeZero), "[  TEST 3]");
        assert_eq!(format!("[{:>3}]", Label::dotted(Digit::D1)), "[ .1]");
        assert_eq!(format!("[{:>3}]", Target::Indirect), "[  I]");
        assert_eq!(format!("[{:>4}]", RegArg::Indirect), "[ (i)]");
        assert_eq!(
            format!("[{:>3}]", RegArg::Direct(Reg::dotted(Digit::D3))),
            "[ .3]"
        );
        assert_eq!(format!("[{:>3}]", RegArg::Matrix(MatrixName::B)), "[  B]");
        assert_eq!(format!("[{:>3}]", ElementArg::Indirect), "[(i)]");
        assert_eq!(format!("[{:>3}]", FlagArg::Number(Digit::D8)), "[  8]");
        assert_eq!(format!("[{:>3}]", FlagArg::Indirect), "[  I]");
        assert_eq!(format!("[{:>3}]", FormatArg::Number(Digit::D8)), "[  8]");
        assert_eq!(format!("[{:>3}]", FormatArg::Indirect), "[  I]");
        assert_eq!(format!("[{:<3}]", DimArg::Registers), "[(i)]");
        assert_eq!(format!("[{:>3}]", DimArg::Indirect), "[  I]");
        assert_eq!(format!("[{:>3}]", DimArg::Matrix(MatrixName::C)), "[  C]");
    }

    #[test]
    fn clear_names_match_the_key_labels() {
        for (key, name) in [
            (Key::Gsb, CLEAR_SIGMA),
            (Key::RollDown, CLEAR_PRGM),
            (Key::SwapXY, CLEAR_REG),
            (Key::Backspace, CLEAR_PREFIX),
        ] {
            let l = key.labels();
            let (bracket, gold) = (l.bracket.unwrap(), l.gold.unwrap());
            assert_eq!(name, format!("{bracket} {gold}"), "{key:?}");
        }
    }

    /// Every op that a clean key sequence of up to 5 keys completes, with the USER mode
    /// it was keyed in and the fewest keys that reach it in that mode. A sequence that
    /// cancels a pending instruction is not clean.
    fn reached() -> Vec<(bool, Op, usize)> {
        fn walk(parser: &Parser, user: bool, depth: usize, found: &mut Vec<(bool, Op, usize)>) {
            for key in Key::ALL {
                if key == Key::On {
                    continue;
                }
                let mut next = parser.clone();
                match next.feed_checked(key) {
                    (_, true) => {}
                    (Some(op), false) => {
                        match found.iter_mut().find(|(u, o, _)| *u == user && *o == op) {
                            Some(entry) => entry.2 = entry.2.min(depth),
                            None => found.push((user, op, depth)),
                        }
                    }
                    (None, false) if depth < 5 && !next.is_idle() => {
                        walk(&next, user, depth + 1, found);
                    }
                    (None, false) => {}
                }
            }
        }
        let mut found = Vec::new();
        for user in [false, true] {
            let mut parser = Parser::default();
            if user {
                parser.toggle_user();
            }
            walk(&parser, user, 1, &mut found);
        }
        found
    }

    /// Every op that `reached` finds, once.
    fn all_ops() -> Vec<Op> {
        let mut ops: Vec<Op> = Vec::new();
        for (_, op, _) in reached() {
            if !ops.contains(&op) {
                ops.push(op);
            }
        }
        ops
    }

    /// The ops that a fresh parser reads from `keys`, and whether it ends idle with no key
    /// cancelling an instruction.
    fn read(keys: &[Key], user: bool) -> (Vec<Op>, bool) {
        let mut parser = Parser::default();
        if user {
            parser.toggle_user();
        }
        let mut ops = Vec::new();
        let mut clean = true;
        for &key in keys {
            let (op, cancelled) = parser.feed_checked(key);
            clean &= !cancelled;
            ops.extend(op);
        }
        (ops, clean && parser.is_idle())
    }

    /// For every instruction left waiting by up to 4 keys, and every key that then
    /// completes it, the instruction's name starts with the waiting one's name. A "User"
    /// form is compared without its `USER`.
    #[test]
    fn pending_names_start_the_names_they_complete() {
        fn walk(parser: &Parser, depth: usize, checked: &mut usize) {
            for key in Key::ALL {
                if key == Key::On {
                    continue;
                }
                let mut next = parser.clone();
                let (op, cancelled) = next.feed_checked(key);
                if cancelled {
                    continue;
                }
                match (parser.pending(), op) {
                    (Some(pending), Some(op)) => {
                        let name = op.to_string();
                        let name = name.strip_prefix("USER ").unwrap_or(&name);
                        assert!(
                            name.starts_with(&pending.to_string()),
                            "{pending:?} named {pending}, completed by {key:?} as {name}"
                        );
                        *checked += 1;
                    }
                    (_, None) if depth < 4 && !next.is_idle() => walk(&next, depth + 1, checked),
                    _ => {}
                }
            }
        }
        let mut checked = 0;
        for user in [false, true] {
            let mut parser = Parser::default();
            if user {
                parser.toggle_user();
            }
            walk(&parser, 1, &mut checked);
        }
        assert!(checked > 1000, "only {checked} completions");
    }

    #[test]
    fn pending_names() {
        let table = [
            ("STO", "STO"),
            ("STO + .", "STO + ."),
            ("STO -", "STO −"),
            ("RCL / .", "RCL ÷ ."),
            ("RCL .", "RCL ."),
            ("STO f", "STO"),
            ("STO g", "STO g"),
            ("RCL g", "RCL g"),
            ("STO CHS", "STO MATRIX"),
            ("RCL CHS", "RCL MATRIX"),
            ("f SIN", "DIM"),
            ("GTO f SIN", "DIM"),
            ("RCL SIN", "RCL DIM"),
            ("f CHS", "MATRIX"),
            ("f EEX", "RESULT"),
            ("f GTO", "HYP"),
            ("g GTO", "HYP⁻¹"),
            ("f 7", "FIX"),
            ("f 8", "SCI"),
            ("f 9", "ENG"),
            ("GTO", "GTO"),
            ("GTO .", "GTO ."),
            ("GSB .", "GSB ."),
            ("GTO CHS", "GTO CHS"),
            ("GTO CHS 0", "GTO CHS 0"),
            ("GTO CHS 0 1", "GTO CHS 01"),
            ("GTO CHS 1 2", "GTO CHS 12"),
            ("f SST", "LBL"),
            ("f SST .", "LBL ."),
            ("f /", "SOLVE"),
            ("f * .", "∫ ."),
            ("g -", "TEST"),
            ("g 4", "SF"),
            ("g 5", "CF"),
            ("g 6", "F?"),
            ("f 4", "x⇄"),
            ("f 5 .", "DSE ."),
            ("f 6", "ISG"),
        ];
        for (keys, name) in table {
            let mut parser = Parser::default();
            for key in keys.split_whitespace() {
                parser.feed_checked(key.parse().unwrap());
            }
            let pending = parser.pending().unwrap();
            assert_eq!(pending.to_string(), name, "{keys}");
        }
    }

    #[test]
    fn keys_read_back_as_the_same_one_op() {
        let ops = all_ops();
        assert!(ops.len() > 1000, "only {} ops", ops.len());
        assert!(ops.iter().any(|op| !op.is_programmable()));
        for op in ops {
            let keys = op.keys();
            let (read, clean) = read(&keys, op.is_user_form());
            assert_eq!(read, [op], "{op} typed as {:?}", op.key_labels());
            assert!(clean, "{op} typed as {:?}", op.key_labels());
            assert_eq!(op.key_labels().len(), keys.len(), "{op}");
        }
    }

    #[test]
    fn goto_line_keys_read_back_at_the_edges() {
        for n in [0, 5, 999] {
            let op = Op::GotoLine(LineNumber::new(n).unwrap());
            let (read, clean) = read(&op.keys(), false);
            assert_eq!(read, [op], "line {n}");
            assert!(clean, "line {n}");
        }
        assert_eq!(LineNumber::new(1000), None);
    }

    #[test]
    fn programmable_ops_are_the_ones_with_a_listing() {
        for op in all_ops() {
            assert_eq!(op.is_programmable(), op.listing().is_some(), "{op:?}");
        }
    }

    #[test]
    fn keys_are_the_shortest_sequence_in_their_mode() {
        let found = reached();
        for op in all_ops() {
            assert!(!op.to_string().is_empty());
            let user = op.is_user_form();
            let shortest = found
                .iter()
                .find(|(u, o, _)| *u == user && *o == op)
                .map(|entry| entry.2);
            assert_eq!(
                Some(op.keys().len()),
                shortest,
                "{op}: {:?}",
                op.key_labels()
            );
        }
    }

    fn r(n: u8) -> RegArg {
        RegArg::Direct(Reg::numbered(Digit::new(n).unwrap()))
    }

    fn rd(n: u8) -> RegArg {
        RegArg::Direct(Reg::dotted(Digit::new(n).unwrap()))
    }

    fn ri() -> RegArg {
        RegArg::Direct(Reg::I)
    }

    fn lbl(n: u8) -> Label {
        Label::numbered(Digit::new(n).unwrap())
    }

    fn lbld(n: u8) -> Label {
        Label::dotted(Digit::new(n).unwrap())
    }

    fn lbla(n: u8) -> Label {
        Label::from_index(20 + n).unwrap()
    }

    fn flag(n: u8) -> FlagArg {
        FlagArg::Number(Digit::new(n).unwrap())
    }

    fn d(n: u8) -> Digit {
        Digit::new(n).unwrap()
    }

    /// Checks the name, the keys as labels and that the keys read back.
    fn check(op: Op, name: &str, labels: &[&str]) {
        assert_eq!(op.to_string(), name);
        assert_eq!(op.key_labels(), labels, "{name}");
        let (read, clean) = read(&op.keys(), op.is_user_form());
        assert_eq!(read, [op], "{name}");
        assert!(clean, "{name}");
    }

    #[test]
    fn labels_and_names_of_the_examples() {
        check(Op::Label(lbld(2)), "LBL .2", &["f", "LBL", ".", "2"]);
        check(
            Op::StoArith(ArithOp::Add, r(1)),
            "STO + 1",
            &["STO", "+", "1"],
        );
        check(Op::Monadic(MonadicFn::Square), "x²", &["g", "x²"]);
        check(Op::Solve(lbla(0)), "SOLVE A", &["f", "SOLVE", "A"]);
        check(
            Op::RclMatrix(MatrixName::B),
            "RCL MATRIX B",
            &["RCL", "MATRIX", "B"],
        );
        check(
            Op::GotoLine(LineNumber::new(1).unwrap()),
            "GTO CHS 001",
            &["GTO", "CHS", "0", "0", "1"],
        );
        check(Op::Dim(DimArg::Registers), "DIM (i)", &["f", "DIM", "(i)"]);
        check(Op::Sto(ri()), "STO I", &["STO", "I"]);
        assert_eq!(Op::Sto(ri()).keys(), [Key::Sto, Key::Tan]);
        assert_eq!(
            Op::Dim(DimArg::Registers).keys(),
            [Key::F, Key::Sin, Key::Cos]
        );
        assert_eq!(
            Op::Label(lbld(2)).keys(),
            [Key::F, Key::Sst, Key::Dot, Key::D2]
        );
        assert_eq!(
            Op::RclMatrix(MatrixName::B).keys(),
            [Key::Rcl, Key::Chs, Key::Ex]
        );
        assert_eq!(
            Op::GotoLine(LineNumber::new(1).unwrap()).keys(),
            [Key::Gto, Key::Chs, Key::D0, Key::D0, Key::D1]
        );
    }

    #[test]
    fn letters_after_the_instructions_that_take_one() {
        let b = MatrixName::B;
        check(Op::Gto(Target::Label(lbla(0))), "GTO A", &["GTO", "A"]);
        check(Op::Gsb(Target::Label(lbla(4))), "GSB E", &["GSB", "E"]);
        check(Op::Gsb(Target::Indirect), "GSB I", &["GSB", "I"]);
        check(Op::Gto(Target::Label(lbl(5))), "GTO 5", &["GTO", "5"]);
        check(Op::Label(lbla(2)), "LBL C", &["f", "LBL", "C"]);
        check(Op::Integrate(lbla(3)), "∫ D", &["f", "∫ˣᵧ", "D"]);
        check(Op::Integrate(lbld(1)), "∫ .1", &["f", "∫ˣᵧ", ".", "1"]);
        check(Op::Sto(RegArg::Matrix(b)), "STO B", &["STO", "B"]);
        check(Op::Rcl(RegArg::Matrix(b)), "RCL B", &["RCL", "B"]);
        check(Op::Dim(DimArg::Matrix(b)), "DIM B", &["f", "DIM", "B"]);
        check(
            Op::RclDim(DimArg::Matrix(b)),
            "RCL DIM B",
            &["RCL", "DIM", "B"],
        );
        check(Op::Dim(DimArg::Indirect), "DIM I", &["f", "DIM", "I"]);
        check(
            Op::RclDim(DimArg::Registers),
            "RCL DIM (i)",
            &["RCL", "DIM", "(i)"],
        );
        check(
            Op::RclDim(DimArg::Indirect),
            "RCL DIM I",
            &["RCL", "DIM", "I"],
        );
        check(Op::StoMatrix(b), "STO MATRIX B", &["STO", "MATRIX", "B"]);
        check(Op::SetResult(b), "RESULT B", &["f", "RESULT", "B"]);
        check(Op::StoResult, "STO RESULT", &["STO", "RESULT"]);
        check(Op::RclResult, "RCL RESULT", &["RCL", "RESULT"]);
        check(
            Op::StoRowCol(ElementArg::Matrix(b)),
            "STO g B",
            &["STO", "g", "B"],
        );
        check(
            Op::RclRowCol(ElementArg::Indirect),
            "RCL g (i)",
            &["RCL", "g", "(i)"],
        );
    }

    #[test]
    fn user_forms_are_keyed_with_user_mode_on() {
        let a = ElementArg::Matrix(MatrixName::A);
        check(Op::StoUser(a), "USER STO A", &["STO", "A"]);
        check(
            Op::RclUser(ElementArg::Indirect),
            "USER RCL (i)",
            &["RCL", "(i)"],
        );
        assert_eq!(
            Op::StoUser(a).keys(),
            Op::Sto(RegArg::Matrix(MatrixName::A)).keys()
        );
        // Without USER mode the same keys are the plain form.
        let (plain, _) = read(&Op::StoUser(a).keys(), false);
        assert_eq!(plain, [Op::Sto(RegArg::Matrix(MatrixName::A))]);
    }

    #[test]
    fn registers_flags_and_tests() {
        check(Op::Exchange(rd(3)), "x⇄ .3", &["f", "x⇄", ".", "3"]);
        check(Op::Dse(rd(0)), "DSE .0", &["f", "DSE", ".", "0"]);
        check(Op::Isg(ri()), "ISG I", &["f", "ISG", "I"]);
        check(Op::Isg(RegArg::Indirect), "ISG (i)", &["f", "ISG", "(i)"]);
        check(Op::Test(Test::XGtY), "TEST 7", &["g", "TEST", "7"]);
        check(Op::Test(Test::XLeY), "x≤y", &["g", "x≤y"]);
        check(Op::Test(Test::XEqZero), "x=0", &["g", "x=0"]);
        check(Op::SetFlag(flag(3)), "SF 3", &["g", "SF", "3"]);
        check(Op::ClearFlag(FlagArg::Indirect), "CF I", &["g", "CF", "I"]);
        check(Op::TestFlag(flag(9)), "F? 9", &["g", "F?", "9"]);
        check(
            Op::Format(FormatKind::Fix, FormatArg::Number(d(4))),
            "FIX 4",
            &["f", "FIX", "4"],
        );
        check(
            Op::Format(FormatKind::Sci, FormatArg::Number(d(0))),
            "SCI 0",
            &["f", "SCI", "0"],
        );
        check(
            Op::Format(FormatKind::Eng, FormatArg::Indirect),
            "ENG I",
            &["f", "ENG", "I"],
        );
        check(
            Op::StoArith(ArithOp::Sub, rd(3)),
            "STO − .3",
            &["STO", "−", ".", "3"],
        );
        check(
            Op::RclArith(ArithOp::Div, RegArg::Indirect),
            "RCL ÷ (i)",
            &["RCL", "÷", "(i)"],
        );
    }

    #[test]
    fn hyperbolic_and_other_functions() {
        check(
            Op::Monadic(MonadicFn::Sinh),
            "HYP SIN",
            &["f", "HYP", "SIN"],
        );
        check(
            Op::Monadic(MonadicFn::Atanh),
            "HYP⁻¹ TAN",
            &["g", "HYP⁻¹", "TAN"],
        );
        check(Op::Monadic(MonadicFn::Asin), "SIN⁻¹", &["g", "SIN⁻¹"]);
        check(Op::Monadic(MonadicFn::Sqrt), "√x", &["√x"]);
        check(Op::Monadic(MonadicFn::ToHms), "→H.MS", &["f", "→H.MS"]);
        check(Op::Dyadic(DyadicFn::Permutations), "Py,x", &["f", "Py,x"]);
        check(Op::Stat(StatFn::Remove), "Σ−", &["g", "Σ−"]);
        check(Op::Stat(StatFn::Recall), "RCL Σ+", &["RCL", "Σ+"]);
        check(Op::Stat(StatFn::Mean), "x̄", &["g", "x̄"]);
        check(Op::Stat(StatFn::Clear), "CLEAR Σ", &["f", "CLEAR Σ"]);
        check(Op::StoRandom, "STO RAN#", &["STO", "RAN#"]);
        check(Op::Random, "RAN#", &["f", "RAN#"]);
        check(Op::MakeComplex, "I", &["f", "I"]);
        check(Op::ShowImaginary, "(i)", &["f", "(i)"]);
        check(Op::SwapReIm, "Re⇄Im", &["f", "Re⇄Im"]);
        check(
            Op::Matrix(MatrixFn::Determinant),
            "MATRIX 9",
            &["f", "MATRIX", "9"],
        );
        check(Op::RollUp, "R↑", &["g", "R↑"]);
        check(Op::UserMode, "USER", &["f", "USER"]);
        check(Op::MemoryStatus, "MEM", &["g", "MEM"]);
    }
}
