//! The instruction that waits for its argument.

use crate::op::{ArithOp, FormatKind};

/// An instruction whose keys have been pressed but which still waits for its argument,
/// with the argument keys typed so far.
///
/// [`Calculator::pending`](crate::Calculator::pending) returns it. The real HP-15C shows
/// none of this: no annunciator lights for HYP, STO, GTO and the rest, and
/// [`Display`](crate::Display) and [`Annunciators`](crate::Annunciators) are unaffected.
/// A front end may use it as an optional extra, for example to highlight the key it
/// expects next.
///
/// An `f` or `g` prefix on its own is not reported: the annunciator shows it, and
/// [`Calculator::pending`](crate::Calculator::pending) is `None`. Where an `f` may come
/// before the argument (`STO f TAN`), the instruction is still reported and the `f`
/// annunciator lights. Elsewhere, as after `HYP` or after a `.`, `f` cancels the
/// instruction and starts a new prefix.
///
/// The `dot` fields tell whether `.` was typed, so that the next digit is a register or
/// label `.0` to `.9`.
///
/// The `Display` text of a value is the calculator's symbols, such as `STO + .` or
/// `HYP⁻¹`.
///
/// The enum may grow, so match it with a wildcard arm.
///
/// # Examples
///
/// ```
/// use hp15c_core::{ArithOp, Calculator, Pending};
///
/// let mut calc = Calculator::new();
/// calc.press_keys("f GTO")?;
/// assert_eq!(calc.pending(), Some(Pending::Hyp));
/// calc.press_keys("SIN")?;
/// assert_eq!(calc.pending(), None);
///
/// // The value keeps what was typed so far.
/// calc.press_keys("STO + .")?;
/// let pending = calc.pending();
/// assert_eq!(pending, Some(Pending::Store { arith: Some(ArithOp::Add), dot: true }));
/// assert_eq!(pending.map(|p| p.to_string()), Some("STO + .".to_string()));
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Pending {
    /// `STO`, then an optional operator `+`, `-`, `*` or `/`, then an optional `.`.
    Store {
        /// The operator typed so far, if any.
        arith: Option<ArithOp>,
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `RCL`, then an optional operator `+`, `-`, `*` or `/`, then an optional `.`.
    Recall {
        /// The operator typed so far, if any.
        arith: Option<ArithOp>,
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `STO g`: waits for `(i)` or a matrix letter.
    StoreRowCol,
    /// `RCL g`: waits for `(i)` or a matrix letter.
    RecallRowCol,
    /// `STO MATRIX` (`STO CHS`): waits for a matrix letter.
    StoreMatrix,
    /// `RCL MATRIX` (`RCL CHS`): waits for a matrix letter.
    RecallMatrix,
    /// `DIM` (`f SIN`): waits for `(i)`, I or a matrix letter.
    Dim,
    /// `RCL DIM` (`RCL SIN`): waits for `(i)`, I or a matrix letter.
    RecallDim,
    /// `MATRIX` (`f CHS`): waits for its digit, 0 to 9.
    Matrix,
    /// `RESULT` (`f EEX`): waits for a matrix letter.
    Result,
    /// `HYP` (`f GTO`): waits for SIN, COS or TAN.
    Hyp,
    /// `HYP⁻¹` (`g GTO`): waits for SIN, COS or TAN.
    HypInverse,
    /// `FIX`, `SCI` or `ENG` (`f 7`, `f 8`, `f 9`): waits for a digit or I.
    Notation(FormatKind),
    /// `GTO`, then an optional `.`.
    Goto {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `GSB`, then an optional `.`.
    Gosub {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `GTO CHS`: waits for the three digits of a program line; the third completes it.
    GotoLine {
        /// How many digits were typed so far, 0 to 2.
        digits: u8,
        /// The number they make, 0 to 99.
        value: u16,
    },
    /// `LBL` (`f SST`), then an optional `.`.
    Label {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `SOLVE` (`f /`), then an optional `.`.
    Solve {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `∫` (the `∫ˣᵧ` key, `f *`), then an optional `.`.
    Integrate {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `TEST` (`g -`): waits for its digit.
    Test,
    /// `SF` (`g 4`): waits for a flag number or I.
    SetFlag,
    /// `CF` (`g 5`): waits for a flag number or I.
    ClearFlag,
    /// `F?` (`g 6`): waits for a flag number or I.
    IsFlagSet,
    /// `x⇄` (`f 4`), then an optional `.`.
    Exchange {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `DSE` (`f 5`), then an optional `.`.
    Dse {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `ISG` (`f 6`), then an optional `.`.
    Isg {
        /// Whether `.` was typed.
        dot: bool,
    },
}
