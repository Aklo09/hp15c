//! Fully decoded calculator instructions.

use crate::memory::Reg;

/// A two-operand arithmetic operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArithOp {
    /// `+`
    Add,
    /// `−`
    Sub,
    /// `×`
    Mul,
    /// `÷`
    Div,
}

/// The trigonometric angle mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AngleMode {
    /// Degrees (the default).
    #[default]
    Deg,
    /// Radians.
    Rad,
    /// Grads.
    Grad,
}

/// One complete instruction, as produced by the key parser.
///
/// An `Op` is a plain value: it carries all its arguments (such as the register of a
/// `STO`) and does not depend on calculator state, so it can be stored as a program line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Op {
    /// A digit key (0 to 9) during number entry.
    Digit(u8),
    /// The decimal point key during number entry.
    DecimalPoint,
    /// EEX: start the exponent of the number being entered.
    Eex,
    /// CHS: negate the number being entered, its exponent after EEX, or X.
    Chs,
    /// `←`: delete the last character entered, or clear X when nothing is being entered.
    Backspace,
    /// ENTER: copy X into Y, lifting the stack, and disable stack lift.
    Enter,
    /// `+`, `−`, `×` or `÷` on Y and X.
    Arith(ArithOp),
    /// `x⇄y`: exchange X and Y.
    SwapXY,
    /// `R↓`: roll the stack down.
    RollDown,
    /// `R↑` (g R↓): roll the stack up.
    RollUp,
    /// `CLx` (g ←): clear X and disable stack lift.
    ClearX,
    /// `LSTx` (g ENTER): recall LASTx into X.
    LastX,
    /// `STO r`: store X in a register.
    Sto(Reg),
    /// `STO + r` and the other three forms: `r = r op X`.
    StoArith(ArithOp, Reg),
    /// `RCL r`: recall a register into X.
    Rcl(Reg),
    /// `RCL + r` and the other three forms: `X = X op r`.
    RclArith(ArithOp, Reg),
    /// `CLEAR REG` (f CLEAR REG): zero all storage registers.
    ClearReg,
    /// `CLEAR PREFIX` (f CLEAR PREFIX): no effect on the stack or registers.
    ClearPrefix,
    /// `FIX n` (n from 0 to 9).
    Fix(u8),
    /// `SCI n` (n from 0 to 9).
    Sci(u8),
    /// `ENG n` (n from 0 to 9).
    Eng(u8),
    /// `DEG`, `RAD` or `GRAD`.
    SetAngle(AngleMode),
}

impl Op {
    /// Whether executing this op ends the number being keyed in.
    ///
    /// The keys that edit the number (digits, `.`, EEX, CHS, `←`) and CLEAR PREFIX
    /// leave it open.
    pub fn terminates_entry(self) -> bool {
        !matches!(
            self,
            Op::Digit(_) | Op::DecimalPoint | Op::Eex | Op::Chs | Op::Backspace | Op::ClearPrefix
        )
    }
}
