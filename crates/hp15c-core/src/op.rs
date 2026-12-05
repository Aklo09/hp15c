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

/// A function of the number in X alone.
///
/// It replaces X with the result, saves the old X in LASTx and enables stack lift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MonadicFn {
    /// `√x`
    Sqrt,
    /// `x²` (g √x)
    Square,
    /// `eˣ`
    Exp,
    /// `LN` (g eˣ)
    Ln,
    /// `10ˣ`
    Exp10,
    /// `LOG` (g 10ˣ)
    Log10,
    /// `1/x`
    Reciprocal,
    /// `ABS` (g CHS)
    Abs,
    /// `INT` (g STO): the integer part, truncating toward zero.
    Int,
    /// `FRAC` (f STO): the fractional part, with the sign of X.
    Frac,
    /// `RND` (g x⇄y): round X to the number of digits the display shows.
    Round,
    /// `SIN`, in the current angle mode.
    Sin,
    /// `COS`, in the current angle mode.
    Cos,
    /// `TAN`, in the current angle mode.
    Tan,
    /// `SIN⁻¹` (g SIN): the result is an angle in the current angle mode.
    Asin,
    /// `COS⁻¹` (g COS): the result is an angle in the current angle mode.
    Acos,
    /// `TAN⁻¹` (g TAN): the result is an angle in the current angle mode.
    Atan,
    /// `HYP SIN` (f GTO SIN)
    Sinh,
    /// `HYP COS` (f GTO COS)
    Cosh,
    /// `HYP TAN` (f GTO TAN)
    Tanh,
    /// `HYP⁻¹ SIN` (g GTO SIN)
    Asinh,
    /// `HYP⁻¹ COS` (g GTO COS)
    Acosh,
    /// `HYP⁻¹ TAN` (g GTO TAN)
    Atanh,
    /// `x!` (f 0): the factorial, or Γ(x + 1) for a non-integer.
    Factorial,
    /// `→H.MS` (f 2): decimal hours to H.MMSSss.
    ToHms,
    /// `→H` (g 2): H.MMSSss to decimal hours.
    ToHours,
    /// `→RAD` (f 3): degrees to radians.
    ToRad,
    /// `→DEG` (g 3): radians to degrees.
    ToDeg,
}

/// A function of Y and X that drops the stack like `+`, `−`, `×` and `÷`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DyadicFn {
    /// `yˣ`
    Power,
    /// `Py,x` (f +): permutations.
    Permutations,
    /// `Cy,x` (g +): combinations.
    Combinations,
}

/// A statistics operation on the sums in R2 to R7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StatFn {
    /// `Σ+`: add the pair (X, Y) to the sums.
    Add,
    /// `Σ−` (g Σ+): remove the pair (X, Y) from the sums.
    Remove,
    /// `CLEAR Σ` (f GSB): zero R2 to R7 and the stack.
    Clear,
    /// `x̄` (g 0): the means of x and y.
    Mean,
    /// `s` (g .): the sample standard deviations of x and y.
    StdDev,
    /// `L.R.` (f Σ+): intercept and slope of the regression line.
    LinearRegression,
    /// `ŷ,r` (f .): the estimate of y at X, and the correlation coefficient.
    Estimate,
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
    /// A function of X alone, such as `SIN` or `LN`.
    Monadic(MonadicFn),
    /// A function of Y and X that drops the stack, such as `yˣ`.
    Dyadic(DyadicFn),
    /// `%` (g yˣ): X becomes Y × X / 100. Y is kept and the stack does not drop.
    Percent,
    /// `Δ%` (g 1/x): X becomes 100 × (X − Y) / Y. Y is kept and the stack does not drop.
    DeltaPercent,
    /// `→P` (g 1): the rectangular pair (x in X, y in Y) becomes r in X and θ in Y.
    ToPolar,
    /// `→R` (f 1): the polar pair (r in X, θ in Y) becomes x in X and y in Y.
    ToRect,
    /// `π` (g EEX): recall π into X.
    Pi,
    /// `RAN#` (f ENTER): next pseudo-random number in [0, 1), into X.
    Random,
    /// `STO RAN#`: seed the random number generator from X.
    StoRandom,
    /// `RCL RAN#`: recall the generator's seed, as a fraction, into X.
    RclRandom,
    /// A statistics operation.
    Stat(StatFn),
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
