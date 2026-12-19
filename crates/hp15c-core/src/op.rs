//! Fully decoded calculator instructions.

use crate::digit::Digit;
use crate::error::OutOfRange;
use crate::listing::{Field, Listing};
use crate::matrix::MatrixName;
use crate::memory::{Reg, RegKind};
use crate::number::Real;
use std::cmp::Ordering;

/// A two-operand arithmetic operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// `CLEAR Σ` (f GSB): zero R2 to R7 and the real X, Y, Z and T. The imaginary stack
    /// is left alone.
    Clear,
    /// `x̄` (g 0): the means of x and y.
    Mean,
    /// `s` (g .): the sample standard deviations of x and y.
    StdDev,
    /// `L.R.` (f Σ+): intercept and slope of the regression line.
    LinearRegression,
    /// `ŷ,r` (f .): the estimate of y at X, and the correlation coefficient.
    Estimate,
    /// `RCL Σ+`: copy Σx (R3) into X and Σy (R5) into Y, lifting the stack twice if lift
    /// is enabled and once if not (Owner's Handbook p. 50). The keycodes `45 49` are
    /// inferred, not shown in any Handbook listing.
    Recall,
}

/// The ten matrix functions of `f MATRIX n` (`n` from 0 to 9).
///
/// MATRIX 0 and 1 set up the matrices and the row and column numbers. MATRIX 2 and 3
/// convert a complex matrix between its partitioned form ZP and the form Z̃ that complex
/// arithmetic needs (Owner's Handbook pp. 164 to 166). MATRIX 4 to 9 are the transpose,
/// `YᵀX`, the residual, the norms and the determinant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MatrixFn {
    /// `MATRIX 0`: dimension all five matrices 0 × 0.
    ClearAll,
    /// `MATRIX 1`: store 1 in R0 and R1, the row and column numbers.
    ResetIndices,
    /// `MATRIX 2`: transform the partitioned form ZP (`2m × n`, real parts above
    /// imaginary parts) into Z̃ (`2m × 2n`, `[[X, −Y], [Y, X]]`).
    PartitionedToTilde,
    /// `MATRIX 3`: transform Z̃ (`2m × 2n`) back into ZP (`2m × n`).
    TildeToPartitioned,
    /// `MATRIX 4`: transpose.
    Transpose,
    /// `MATRIX 5`: transpose of Y times X.
    TransposeMultiply,
    /// `MATRIX 6`: residual.
    Residual,
    /// `MATRIX 7`: row norm.
    RowNorm,
    /// `MATRIX 8`: Frobenius norm.
    FrobeniusNorm,
    /// `MATRIX 9`: determinant, with LU decomposition.
    Determinant,
}

impl MatrixFn {
    /// The function selected by the digit of `MATRIX n`.
    pub const fn from_digit(d: Digit) -> MatrixFn {
        match d.get() {
            0 => MatrixFn::ClearAll,
            1 => MatrixFn::ResetIndices,
            2 => MatrixFn::PartitionedToTilde,
            3 => MatrixFn::TildeToPartitioned,
            4 => MatrixFn::Transpose,
            5 => MatrixFn::TransposeMultiply,
            6 => MatrixFn::Residual,
            7 => MatrixFn::RowNorm,
            8 => MatrixFn::FrobeniusNorm,
            // A `Digit` is at most 9.
            _ => MatrixFn::Determinant,
        }
    }

    /// The digit `n` of `MATRIX n`.
    pub const fn digit(self) -> Digit {
        match self {
            MatrixFn::ClearAll => Digit::D0,
            MatrixFn::ResetIndices => Digit::D1,
            MatrixFn::PartitionedToTilde => Digit::D2,
            MatrixFn::TildeToPartitioned => Digit::D3,
            MatrixFn::Transpose => Digit::D4,
            MatrixFn::TransposeMultiply => Digit::D5,
            MatrixFn::Residual => Digit::D6,
            MatrixFn::RowNorm => Digit::D7,
            MatrixFn::FrobeniusNorm => Digit::D8,
            MatrixFn::Determinant => Digit::D9,
        }
    }
}

/// One complete instruction, as produced by the key parser.
///
/// An `Op` is a plain value: it carries all its arguments (such as the register of a
/// `STO`) and does not depend on calculator state, so it can be stored as a program line.
///
/// The enum is `#[non_exhaustive]`: new instructions can be added without a breaking
/// change, so a `match` on it needs a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Op {
    /// A digit key (0 to 9) during number entry.
    Digit(Digit),
    /// The decimal point key during number entry.
    DecimalPoint,
    /// EEX: start the exponent of the number being entered.
    Eex,
    /// CHS: negate the number being entered, its exponent after EEX, or X (every element of
    /// the matrix when X holds a descriptor).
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
    Sto(RegArg),
    /// `STO + r` and the other three forms: `r = r op X`.
    StoArith(ArithOp, RegArg),
    /// `RCL r`: recall a register into X.
    Rcl(RegArg),
    /// The "User" form of `STO A` to `STO E` and `STO (i)`: the store of [`Op::Sto`],
    /// then the row and column numbers in R0 and R1 move to the next element of the
    /// matrix, as USER mode does on the keyboard (Owner's Handbook pp. 144 and 176).
    /// When they wrap back to 1 a program skips its next line. It is the instruction
    /// keyed in while USER mode is on, and a program lists it with `u` after the line
    /// number. It never moves R0 and R1 when the register is not a matrix element
    /// (`(i)` with a number in I).
    StoUser(ElementArg),
    /// The "User" form of `RCL A` to `RCL E` and `RCL (i)`: see [`Op::StoUser`].
    RclUser(ElementArg),
    /// `STO g A` to `STO g E` and `STO g (i)`: store the number in Z in the element of
    /// the matrix at row Y and column X. The stack drops twice, so X is the stored value
    /// and Y, Z and T hold T. LASTx does not change (Owner's Handbook pp. 146 and 176).
    /// With a number in I, `(i)` is register (i): Y and X are consumed but ignored.
    StoRowCol(ElementArg),
    /// `RCL g A` to `RCL g E` and `RCL g (i)`: recall the element of the matrix at row Y
    /// and column X. Row and column are lost and the element is lifted into X.
    /// LASTx does not change. With a number in I, `(i)` is register (i): Y and X are
    /// consumed but ignored.
    RclRowCol(ElementArg),
    /// `RCL + r` and the other three forms: `X = X op r`. LASTx does not change (measured
    /// on an original HP-15C, issue 11).
    RclArith(ArithOp, RegArg),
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
    /// `FIX`, `SCI` or `ENG` (f 7, f 8, f 9): set the notation. The digit count is a digit
    /// from 0 to 9, or with `I` it comes from register I.
    ///
    /// With `I` the count is the integer part of I limited to -6 to 9 (a count below 0
    /// shows as 0 digits but is kept for ∫). Error 1 if I holds a matrix descriptor.
    Format(FormatKind, FormatArg),
    /// `DEG`, `RAD` or `GRAD`.
    SetAngle(AngleMode),
    /// `LBL` (f SST): mark a program line with a label.
    Label(Label),
    /// `GTO` label, or `GTO I`: continue the program at a label.
    Gto(Target),
    /// `GSB` label, or `GSB I`: run the subroutine at a label and return after it.
    Gsb(Target),
    /// `SOLVE` label (f ÷, then the label; I is not accepted): find a root of f(x) = 0,
    /// where f is the subroutine at the label, starting from the estimates in Y and X
    /// (Owner's Handbook Section 13 and Appendix D). Programmable, two bytes.
    ///
    /// Before each run of the subroutine, x fills X, Y, Z and T of the real stack and
    /// the subroutine returns f(x) in X (the real part in complex mode, and a descriptor
    /// is Error 1). When the search ends, X is the root (or with no root the estimate
    /// with the smallest |f|), Y the previous estimate, Z f(X) and T what the last run
    /// left in Y; LASTx is whatever the subroutine left, and stack lift is enabled. A
    /// root continues the program at the next line. From the keyboard the program stops
    /// and X shows; with no root a keyboard SOLVE shows Error 8, and a program line skips
    /// the next line with no error (p. 192).
    ///
    /// A program line uses one pending return and each run of the subroutine another; a
    /// keyboard SOLVE uses none of its own. It holds 5 free registers of the pool while it
    /// works. Errors, in this order: 7 for a SOLVE program line inside a SOLVE, 4 for a
    /// missing label, 5 for no room on the return stack (program line only), 10 for no
    /// room in the pool, 1 for a descriptor in X or Y. A keyboard SOLVE first clears the
    /// return stack and drops a SOLVE halted earlier, as a keyboard GSB clears the
    /// returns. An error inside the subroutine stops the program on the failing line and
    /// keeps the SOLVE, so R/S runs that line again and the SOLVE goes on (measured on an
    /// original HP-15C, 2026-12-09). Only Error 1, a descriptor in X at the subroutine's
    /// RTN, drops it.
    Solve(Label),
    /// `∫` label (f ×, then the label; I is not accepted): integrate the function that
    /// the subroutine at the label computes, from the limit in Y to the limit in X
    /// (Owner's Handbook Section 14 and Appendix E). Programmable, two bytes. A negative
    /// integral comes from a lower limit in X.
    ///
    /// Before each run of the subroutine, x fills X, Y, Z and T of the real stack and
    /// the subroutine returns f(x) in X, as for [`Op::Solve`]. When the integration
    /// ends, X is the integral, Y its uncertainty, Z the limit that was in X and T the
    /// limit that was in Y. LASTx holds the latest approximation while the integration
    /// runs and the integral at the end, and stack lift is enabled. The uncertainty
    /// comes from the display format: FIX n gives each function value an absolute
    /// uncertainty of 0.5×10⁻ⁿ, SCI n and ENG n a relative one (`FIX I` and the like with
    /// a negative I count down to n = −6). A program line continues at the next line; from
    /// the keyboard the program stops and X shows.
    ///
    /// A program line uses one pending return and each run of the subroutine another; a
    /// keyboard ∫ uses none of its own. It holds 23 free registers of the pool while it
    /// works. Errors, in this order: 7 for a ∫ program line inside a ∫, 4 for a missing
    /// label, 5 for no room on the return stack (program line only), 10 for no room in
    /// the pool, 1 for a descriptor in X or Y. A keyboard ∫ first clears the return stack
    /// and drops a SOLVE or ∫ halted earlier. An error inside the subroutine stops the
    /// program on the failing line and keeps the ∫, so R/S runs that line again and the ∫
    /// goes on (*unverified*; measured only for SOLVE). Only Error 1, a descriptor in X at
    /// the subroutine's RTN, drops it. A SOLVE can run inside the subroutine of a ∫ and a ∫
    /// inside the subroutine of a SOLVE (Owner's Handbook pp. 193 and 203).
    Integrate(Label),
    /// `RTN` (g GSB): end the program, or return from a subroutine.
    Rtn,
    /// `R/S`: start or stop the program.
    RunStop,
    /// `PSE` (f R/S): pause about one second to show X.
    Pause,
    /// A conditional test (`x≤y`, `x=0` or `TEST n`): run the next program line only if it holds.
    Test(Test),
    /// `SF n` (g 4): set a flag.
    SetFlag(FlagArg),
    /// `CF n` (g 5): clear a flag.
    ClearFlag(FlagArg),
    /// `F? n` (g 6): run the next program line only if the flag is set.
    TestFlag(FlagArg),
    /// `x⇄ r` (f 4): exchange X with a register.
    Exchange(RegArg),
    /// `DSE r` (f 5): decrement the loop counter in a register and skip the next line when it is at or below its limit.
    Dse(RegArg),
    /// `ISG r` (f 6): increment the loop counter in a register and skip the next line when it is above its limit.
    Isg(RegArg),
    /// `DIM` (f SIN) with `(i)` (COS), `I` (TAN) or a matrix letter: set the highest data
    /// register, or dimension a matrix. See [`DimArg`] for each form.
    Dim(DimArg),
    /// `RCL DIM` (RCL SIN) with `(i)` (COS), `I` (TAN) or a matrix letter: recall the
    /// highest data register number, or the dimensions of a matrix. See [`DimArg`] for
    /// each form.
    RclDim(DimArg),
    /// `RCL MATRIX A` to `RCL MATRIX E`: recall the matrix descriptor into X.
    RclMatrix(MatrixName),
    /// `STO MATRIX A` to `STO MATRIX E`: copy the matrix whose descriptor is in X into the
    /// matrix, redimensioning it, or store the number in X in every element.
    StoMatrix(MatrixName),
    /// `RESULT A` to `RESULT E` (f EEX, then the letter): designate the result matrix.
    SetResult(MatrixName),
    /// `STO RESULT`: designate the matrix whose descriptor is in X as the result matrix.
    /// A number in X is Error 11 (Owner's Handbook p. 208).
    StoResult,
    /// `RCL RESULT`: recall the descriptor of the result matrix into X.
    RclResult,
    /// `MATRIX n` (f CHS, then a digit).
    Matrix(MatrixFn),
    /// `GTO CHS nnn`: move the program pointer to line `nnn` (000 to 999) and clear the
    /// pending subroutine returns. Not programmable.
    GotoLine(u16),
    /// `P/R` (g R/S): switch between run and program mode. Not programmable.
    ProgramMode,
    /// `SST`: in program mode, step forward one program line (wrapping to line 000 after the
    /// last). In Run mode, execute the line at the program position, branching as a running
    /// program would, and stop. Not programmable.
    SingleStep,
    /// `BST` (g SST): step back one program line. Not programmable.
    BackStep,
    /// `MEM` (g RCL): show the memory status. Not programmable.
    MemoryStatus,
    /// `CLEAR PRGM` (f R↓): in program mode, delete every program line; in run mode, move
    /// to line 000 and keep the program. Both clear the pending subroutine returns. Not
    /// programmable.
    ClearProgram,
    /// `USER` (f RCL): toggle USER mode. Not programmable.
    UserMode,
    /// `I` (f TAN): turn complex mode on, then build the complex number (real Y, real X)
    /// in X. Imaginary X takes the old real X and real X takes the old real Y. Both
    /// stacks drop.
    MakeComplex,
    /// `Re⇄Im` (f −): turn complex mode on, then exchange real X and imaginary X.
    SwapReIm,
    /// `(i)` (f COS): show imaginary X until the next key. Not programmable; Error 3
    /// outside complex mode.
    ShowImaginary,
}

/// How an instruction changes the stack-lift flag once it has executed.
///
/// The classification follows Appendix B of the HP-15C Owner's Handbook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LiftEffect {
    /// The next number keyed in or recalled is lifted over X.
    Enable,
    /// The next number keyed in or recalled overwrites X.
    Disable,
    /// The flag keeps the value it had before the instruction.
    Neutral,
}

impl Op {
    /// The effect of this instruction on stack lift, per Appendix B of the HP-15C Owner's
    /// Handbook.
    ///
    /// ENTER, CLx, Σ+, Σ− and `←` disable lift. The display-format and angle settings,
    /// BST, SST, MEM, `(i)`, USER, CLEAR PREFIX, CLEAR REG, CLEAR Σ, PSE, R/S, P/R and
    /// GTO CHS nnn leave it as it was. Every other instruction enables it, including DIM,
    /// MATRIX 0 and 1, RESULT and the STO and RCL forms of MATRIX, DIM and RESULT: a
    /// recalled descriptor lifts the stack like a recalled number (p. 175).
    ///
    /// While a number is being keyed in, the digit-entry keys leave the flag unchanged
    /// whatever this returns (Appendix B, footnote); [`Calculator`](crate::Calculator)
    /// applies that rule.
    pub fn lift_effect(self) -> LiftEffect {
        match self {
            Op::Enter | Op::ClearX | Op::Backspace => LiftEffect::Disable,
            Op::Stat(StatFn::Add | StatFn::Remove) => LiftEffect::Disable,
            Op::Format(..)
            | Op::SetAngle(_)
            | Op::GotoLine(_)
            | Op::BackStep
            | Op::SingleStep
            | Op::MemoryStatus
            | Op::UserMode
            | Op::ClearPrefix
            | Op::ClearReg
            | Op::Stat(StatFn::Clear)
            | Op::Pause
            | Op::RunStop
            | Op::ProgramMode
            | Op::ShowImaginary => LiftEffect::Neutral,
            Op::Digit(_)
            | Op::DecimalPoint
            | Op::Eex
            | Op::Chs
            | Op::Arith(_)
            | Op::SwapXY
            | Op::RollDown
            | Op::RollUp
            | Op::LastX
            | Op::Sto(_)
            | Op::StoArith(..)
            | Op::Rcl(_)
            | Op::StoUser(_)
            | Op::RclUser(_)
            | Op::StoRowCol(_)
            | Op::RclRowCol(_)
            | Op::RclArith(..)
            | Op::Monadic(_)
            | Op::Dyadic(_)
            | Op::Percent
            | Op::DeltaPercent
            | Op::ToPolar
            | Op::ToRect
            | Op::Pi
            | Op::Random
            | Op::StoRandom
            | Op::RclRandom
            | Op::Stat(
                StatFn::Mean
                | StatFn::StdDev
                | StatFn::LinearRegression
                | StatFn::Estimate
                | StatFn::Recall,
            )
            | Op::Label(_)
            | Op::Gto(_)
            | Op::Gsb(_)
            | Op::Solve(_)
            | Op::Integrate(_)
            | Op::Rtn
            | Op::Test(_)
            | Op::SetFlag(_)
            | Op::ClearFlag(_)
            | Op::TestFlag(_)
            | Op::Exchange(_)
            | Op::Dse(_)
            | Op::Isg(_)
            | Op::Dim(_)
            | Op::RclDim(_)
            | Op::RclMatrix(_)
            | Op::StoMatrix(_)
            | Op::SetResult(_)
            | Op::StoResult
            | Op::RclResult
            | Op::Matrix(_)
            | Op::MakeComplex
            | Op::SwapReIm
            | Op::ClearProgram => LiftEffect::Enable,
        }
    }

    /// Whether executing this op ends the number being keyed in.
    ///
    /// Only the keys that edit the number (digits, `.`, EEX, CHS, `←`) leave it open.
    /// CLEAR PREFIX ends it, though it leaves stack lift as it was (measured on an
    /// original HP-15C, 2026-12-09: `1 2 f CLEAR PREFIX 3 +` gives 15).
    pub fn terminates_entry(self) -> bool {
        !matches!(
            self,
            Op::Digit(_) | Op::DecimalPoint | Op::Eex | Op::Chs | Op::Backspace
        )
    }
}

/// A register operand of `STO`, `RCL`, `x⇄`, `DSE` and `ISG`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RegArg {
    /// A named register: R0 to R9, R.0 to R.9, or I.
    Direct(Reg),
    /// `(i)` (the COS key): the data register whose number is the absolute value of the
    /// integer part of I (0 to 9 are R0 to R9, 10 to 19 are R.0 to R.9, 20 to 65 are
    /// R20 to R65). R20 to R65 can be reached only this way. When I holds a matrix
    /// descriptor it is the element of that matrix at row R0 and column R1 instead.
    Indirect,
    /// A matrix letter A to E: the element of that matrix at row R0 and column R1, used
    /// like a storage register (Owner's Handbook p. 173).
    Matrix(MatrixName),
}

/// The matrix operand of the instructions that take a matrix element by row and column:
/// [`Op::StoUser`], [`Op::RclUser`], [`Op::StoRowCol`] and [`Op::RclRowCol`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElementArg {
    /// A matrix letter A to E.
    Matrix(MatrixName),
    /// `(i)` (the COS key): the matrix whose descriptor is in I. With a number in I, the
    /// data register that number names, as for [`RegArg::Indirect`].
    Indirect,
}

impl From<ElementArg> for RegArg {
    fn from(arg: ElementArg) -> RegArg {
        match arg {
            ElementArg::Matrix(name) => RegArg::Matrix(name),
            ElementArg::Indirect => RegArg::Indirect,
        }
    }
}

/// One of the 25 program labels.
///
/// A label is stored as its index, which is also the value I holds for `GTO I`: 0 to 9
/// are labels 0 to 9, 10 to 19 are labels .0 to .9, and 20 to 24 are labels A to E.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8"))]
pub struct Label(u8);

/// Number of labels: 0 to 9, .0 to .9 and A to E.
const LABEL_COUNT: u8 = 25;

impl TryFrom<u8> for Label {
    type Error = OutOfRange;

    /// The label with index `v` (see the type docs), or [`OutOfRange`] above 24.
    /// [`Label::from_index`] gives an `Option` instead.
    fn try_from(v: u8) -> Result<Label, OutOfRange> {
        Label::from_index(v).ok_or(OutOfRange::new("label index", v))
    }
}

impl Label {
    /// Label A.
    pub const A: Label = Label(20);
    /// Label B.
    pub const B: Label = Label(21);
    /// Label C.
    pub const C: Label = Label(22);
    /// Label D.
    pub const D: Label = Label(23);
    /// Label E.
    pub const E: Label = Label(24);

    /// Label `n`.
    pub const fn numbered(n: Digit) -> Label {
        Label(n.get())
    }

    /// Label `.n`.
    pub const fn dotted(n: Digit) -> Label {
        Label(n.get() + 10)
    }

    /// The label with this index (see the type docs). Returns `None` above 24.
    pub fn from_index(n: u8) -> Option<Label> {
        (n < LABEL_COUNT).then_some(Label(n))
    }

    /// The index of the label: 0 to 24.
    pub fn index(self) -> u8 {
        self.0
    }

    /// Whether this is one of the labels .0 to .9.
    pub fn is_dotted(self) -> bool {
        (10..20).contains(&self.0)
    }

    fn field(self) -> Field {
        match self.0 {
            0..=9 => Field::Code(self.0),
            10..=19 => Field::Dotted(self.0 - 10),
            n => Field::Code(n - 9),
        }
    }
}

/// The operand of `GTO` and `GSB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Target {
    /// A named label.
    Label(Label),
    /// `I` (the TAN key): the label whose index is in register I.
    Indirect,
}

/// The flag operand of `SF`, `CF` and `F?`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FlagArg {
    /// Flag 0 to 9.
    Number(Digit),
    /// `I` (the TAN key): the flag whose number is in register I.
    Indirect,
}

impl FlagArg {
    fn code(self) -> u8 {
        match self {
            FlagArg::Number(n) => n.get(),
            FlagArg::Indirect => 25,
        }
    }
}

/// The 12 conditional tests. A program runs the line after a test only if it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Test {
    /// `x≤y` (g ÷)
    XLeY,
    /// `x=0` (g ×)
    XEqZero,
    /// `x≠0` (TEST 0)
    XNeZero,
    /// `x>0` (TEST 1)
    XGtZero,
    /// `x<0` (TEST 2)
    XLtZero,
    /// `x≥0` (TEST 3)
    XGeZero,
    /// `x≤0` (TEST 4)
    XLeZero,
    /// `x=y` (TEST 5)
    XEqY,
    /// `x≠y` (TEST 6)
    XNeY,
    /// `x>y` (TEST 7)
    XGtY,
    /// `x<y` (TEST 8)
    XLtY,
    /// `x≥y` (TEST 9)
    XGeY,
}

impl Test {
    /// Whether the test holds for the values in X and Y.
    ///
    /// Values compare by numeric value, so +0 and −0 are equal.
    pub fn holds(self, x: Real, y: Real) -> bool {
        let vs_zero = x.cmp(&Real::ZERO);
        let vs_y = x.cmp(&y);
        match self {
            Test::XLeY => vs_y != Ordering::Greater,
            Test::XEqZero => vs_zero == Ordering::Equal,
            Test::XNeZero => vs_zero != Ordering::Equal,
            Test::XGtZero => vs_zero == Ordering::Greater,
            Test::XLtZero => vs_zero == Ordering::Less,
            Test::XGeZero => vs_zero != Ordering::Less,
            Test::XLeZero => vs_zero != Ordering::Greater,
            Test::XEqY => vs_y == Ordering::Equal,
            Test::XNeY => vs_y != Ordering::Equal,
            Test::XGtY => vs_y == Ordering::Greater,
            Test::XLtY => vs_y == Ordering::Less,
            Test::XGeY => vs_y != Ordering::Less,
        }
    }
}

/// The notation set by `FIX`, `SCI` and `ENG`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FormatKind {
    /// `FIX` (f 7)
    Fix,
    /// `SCI` (f 8)
    Sci,
    /// `ENG` (f 9)
    Eng,
}

impl FormatKind {
    /// The keycode of the digit key that selects the notation: 7, 8 or 9.
    fn code(self) -> u8 {
        match self {
            FormatKind::Fix => 7,
            FormatKind::Sci => 8,
            FormatKind::Eng => 9,
        }
    }
}

/// The digit-count operand of `FIX`, `SCI` and `ENG`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FormatArg {
    /// A digit count from 0 to 9.
    Number(Digit),
    /// `I` (the TAN key): the digit count is taken from register I.
    Indirect,
}

impl FormatArg {
    fn code(self) -> u8 {
        match self {
            FormatArg::Number(n) => n.get(),
            FormatArg::Indirect => 25,
        }
    }
}

/// The operand of `DIM` and `RCL DIM`: the data registers or a matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DimArg {
    /// `(i)` (the COS key): the highest data register.
    ///
    /// `DIM (i)` sets the highest data register to the integer part of X. A value below
    /// 1 gives R1; a value above 65 is Error 10. `RCL DIM (i)` recalls the highest data
    /// register number, `dd`, into X.
    Registers,
    /// `I` (the TAN key): the matrix whose descriptor is in register I.
    ///
    /// Works like `DIM A` to `DIM E` and `RCL DIM A` to `RCL DIM E` on that matrix. Error
    /// 11 if I holds a number (Owner's Handbook pp. 174 and 208).
    Indirect,
    /// Matrix `A` to `E`.
    ///
    /// `DIM` dimensions the matrix to |int Y| rows and |int X| columns. Either count 0
    /// gives 0 × 0. Error 10 if the pool has no room for the elements. The stack is
    /// unchanged. `RCL DIM` recalls the rows of the matrix into Y and its columns into X.
    Matrix(MatrixName),
}

/// The keycode of an arithmetic operator key.
fn arith_code(a: ArithOp) -> u8 {
    match a {
        ArithOp::Add => 40,
        ArithOp::Sub => 30,
        ArithOp::Mul => 20,
        ArithOp::Div => 10,
    }
}

/// The keycodes of a function of X, from the first prefix key on.
fn monadic_codes(f: MonadicFn) -> &'static [u8] {
    match f {
        MonadicFn::Sqrt => &[11],
        MonadicFn::Square => &[43, 11],
        MonadicFn::Exp => &[12],
        MonadicFn::Ln => &[43, 12],
        MonadicFn::Exp10 => &[13],
        MonadicFn::Log10 => &[43, 13],
        MonadicFn::Reciprocal => &[15],
        MonadicFn::Abs => &[43, 16],
        MonadicFn::Int => &[43, 44],
        MonadicFn::Frac => &[42, 44],
        MonadicFn::Round => &[43, 34],
        MonadicFn::Sin => &[23],
        MonadicFn::Cos => &[24],
        MonadicFn::Tan => &[25],
        MonadicFn::Asin => &[43, 23],
        MonadicFn::Acos => &[43, 24],
        MonadicFn::Atan => &[43, 25],
        MonadicFn::Sinh => &[42, 22, 23],
        MonadicFn::Cosh => &[42, 22, 24],
        MonadicFn::Tanh => &[42, 22, 25],
        MonadicFn::Asinh => &[43, 22, 23],
        MonadicFn::Acosh => &[43, 22, 24],
        MonadicFn::Atanh => &[43, 22, 25],
        MonadicFn::Factorial => &[42, 0],
        MonadicFn::ToHms => &[42, 2],
        MonadicFn::ToHours => &[43, 2],
        MonadicFn::ToRad => &[42, 3],
        MonadicFn::ToDeg => &[43, 3],
    }
}

/// The keycodes of a conditional test.
fn test_codes(t: Test) -> &'static [u8] {
    match t {
        Test::XLeY => &[43, 10],
        Test::XEqZero => &[43, 20],
        Test::XNeZero => &[43, 30, 0],
        Test::XGtZero => &[43, 30, 1],
        Test::XLtZero => &[43, 30, 2],
        Test::XGeZero => &[43, 30, 3],
        Test::XLeZero => &[43, 30, 4],
        Test::XEqY => &[43, 30, 5],
        Test::XNeY => &[43, 30, 6],
        Test::XGtY => &[43, 30, 7],
        Test::XLtY => &[43, 30, 8],
        Test::XGeY => &[43, 30, 9],
    }
}

fn reg_field(arg: RegArg) -> Field {
    match arg {
        RegArg::Direct(reg) => match reg.kind() {
            RegKind::Numbered(n) => Field::Code(n.get()),
            RegKind::Dotted(n) => Field::Dotted(n.get()),
            RegKind::Index => Field::Code(25),
        },
        RegArg::Indirect => Field::Code(24),
        RegArg::Matrix(name) => matrix_field(name),
    }
}

fn element_field(arg: ElementArg) -> Field {
    reg_field(arg.into())
}

/// The keycode of the letter key that names a matrix: 11 for A to 15 for E.
fn matrix_field(name: MatrixName) -> Field {
    Field::Code(match name {
        MatrixName::A => 11,
        MatrixName::B => 12,
        MatrixName::C => 13,
        MatrixName::D => 14,
        MatrixName::E => 15,
    })
}

fn dim_field(arg: DimArg) -> Field {
    match arg {
        DimArg::Registers => Field::Code(24),
        DimArg::Indirect => Field::Code(25),
        DimArg::Matrix(name) => matrix_field(name),
    }
}

fn target_field(target: Target) -> Field {
    match target {
        Target::Label(label) => label.field(),
        Target::Indirect => Field::Code(25),
    }
}

fn list(fields: &[Field]) -> Option<Listing> {
    Some(Listing::new(fields))
}

fn codes(codes: &[u8]) -> Option<Listing> {
    Some(Listing::from_codes(codes))
}

impl Op {
    /// The keycodes of this instruction as a program line, or `None` if the
    /// instruction cannot be stored in a program (see [`Op::is_programmable`]).
    ///
    /// ```
    /// use hp15c_core::{Label, Op};
    /// let lbl_a = Op::Label(Label::A);
    /// assert_eq!(lbl_a.listing().unwrap().to_string(), "42,21,11");
    /// assert!(Op::ProgramMode.listing().is_none());
    /// ```
    pub fn listing(self) -> Option<Listing> {
        use Field::Code as C;
        match self {
            Op::Digit(d) => codes(&[d.get()]),
            Op::DecimalPoint => codes(&[48]),
            Op::Eex => codes(&[26]),
            Op::Chs => codes(&[16]),
            Op::Enter => codes(&[36]),
            Op::Arith(a) => codes(&[arith_code(a)]),
            Op::SwapXY => codes(&[34]),
            Op::RollDown => codes(&[33]),
            Op::RollUp => codes(&[43, 33]),
            Op::ClearX => codes(&[43, 35]),
            Op::LastX => codes(&[43, 36]),
            Op::Sto(r) => list(&[C(44), reg_field(r)]),
            Op::StoArith(a, r) => list(&[C(44), C(arith_code(a)), reg_field(r)]),
            Op::Rcl(r) => list(&[C(45), reg_field(r)]),
            Op::StoUser(e) => list(&[C(44), element_field(e)]),
            Op::RclUser(e) => list(&[C(45), element_field(e)]),
            Op::StoRowCol(e) => list(&[C(44), C(43), element_field(e)]),
            Op::RclRowCol(e) => list(&[C(45), C(43), element_field(e)]),
            Op::RclArith(a, r) => list(&[C(45), C(arith_code(a)), reg_field(r)]),
            Op::Monadic(f) => codes(monadic_codes(f)),
            Op::Dyadic(DyadicFn::Power) => codes(&[14]),
            Op::Dyadic(DyadicFn::Permutations) => codes(&[42, 40]),
            Op::Dyadic(DyadicFn::Combinations) => codes(&[43, 40]),
            Op::Percent => codes(&[43, 14]),
            Op::DeltaPercent => codes(&[43, 15]),
            Op::ToPolar => codes(&[43, 1]),
            Op::ToRect => codes(&[42, 1]),
            Op::Pi => codes(&[43, 26]),
            Op::Random => codes(&[42, 36]),
            Op::StoRandom => codes(&[44, 36]),
            Op::RclRandom => codes(&[45, 36]),
            Op::Stat(StatFn::Add) => codes(&[49]),
            Op::Stat(StatFn::Remove) => codes(&[43, 49]),
            Op::Stat(StatFn::Clear) => codes(&[42, 32]),
            Op::Stat(StatFn::Mean) => codes(&[43, 0]),
            Op::Stat(StatFn::StdDev) => codes(&[43, 48]),
            Op::Stat(StatFn::LinearRegression) => codes(&[42, 49]),
            Op::Stat(StatFn::Estimate) => codes(&[42, 48]),
            Op::Stat(StatFn::Recall) => codes(&[45, 49]),
            Op::ClearReg => codes(&[42, 34]),
            Op::Format(kind, arg) => codes(&[42, kind.code(), arg.code()]),
            Op::SetAngle(AngleMode::Deg) => codes(&[43, 7]),
            Op::SetAngle(AngleMode::Rad) => codes(&[43, 8]),
            Op::SetAngle(AngleMode::Grad) => codes(&[43, 9]),
            Op::Label(l) => list(&[C(42), C(21), l.field()]),
            Op::Gto(t) => list(&[C(22), target_field(t)]),
            Op::Gsb(t) => list(&[C(32), target_field(t)]),
            Op::Solve(l) => list(&[C(42), C(10), l.field()]),
            Op::Integrate(l) => list(&[C(42), C(20), l.field()]),
            Op::Rtn => codes(&[43, 32]),
            Op::RunStop => codes(&[31]),
            Op::Pause => codes(&[42, 31]),
            Op::Test(t) => codes(test_codes(t)),
            Op::SetFlag(f) => codes(&[43, 4, f.code()]),
            Op::ClearFlag(f) => codes(&[43, 5, f.code()]),
            Op::TestFlag(f) => codes(&[43, 6, f.code()]),
            Op::Exchange(r) => list(&[C(42), C(4), reg_field(r)]),
            Op::Dse(r) => list(&[C(42), C(5), reg_field(r)]),
            Op::Isg(r) => list(&[C(42), C(6), reg_field(r)]),
            Op::Dim(a) => list(&[C(42), C(23), dim_field(a)]),
            Op::RclDim(a) => list(&[C(45), C(23), dim_field(a)]),
            Op::RclMatrix(m) => list(&[C(45), C(16), matrix_field(m)]),
            Op::StoMatrix(m) => list(&[C(44), C(16), matrix_field(m)]),
            Op::SetResult(m) => list(&[C(42), C(26), matrix_field(m)]),
            Op::StoResult => codes(&[44, 26]),
            Op::RclResult => codes(&[45, 26]),
            Op::Matrix(f) => codes(&[42, 16, f.digit().get()]),
            Op::MakeComplex => codes(&[42, 25]),
            Op::SwapReIm => codes(&[42, 30]),
            Op::Backspace
            | Op::ClearPrefix
            | Op::GotoLine(_)
            | Op::ProgramMode
            | Op::SingleStep
            | Op::BackStep
            | Op::MemoryStatus
            | Op::ClearProgram
            | Op::UserMode
            | Op::ShowImaginary => None,
        }
    }

    /// Whether the instruction can be stored as a program line.
    ///
    /// `←`, CLEAR PREFIX, GTO CHS nnn, P/R, SST, BST, MEM, CLEAR PRGM, USER and `(i)` cannot.
    pub fn is_programmable(self) -> bool {
        self.listing().is_some()
    }

    /// Whether this is the "User" form of `STO` or `RCL`, which a program lists with `u`
    /// in place of the dash after the line number.
    pub fn is_user_form(self) -> bool {
        matches!(self, Op::StoUser(_) | Op::RclUser(_))
    }

    /// The program memory the instruction takes, in bytes (1 or 2), or 0 if it is not
    /// programmable.
    ///
    /// Two bytes: `LBL .n`, `GTO .n`, `GSB .n`, `SF`, `CF`, `F?`, `FIX`, `SCI` and `ENG` (all
    /// forms), `x⇄`, `DSE` and `ISG` on R2 to R.9, `STO` and `RCL` with an arithmetic
    /// operator, `MATRIX n`, `STO MATRIX A` to `E`, `SOLVE` and `∫` (every label), the "User"
    /// forms
    /// of `STO` and `RCL` ([`Op::StoUser`], [`Op::RclUser`]), and `STO g (i)` and
    /// `RCL g (i)`. Everything
    /// else, including `DIM A` to `E` and `DIM I`, `RCL MATRIX`, the RESULT forms and
    /// `STO g A` to `E`, takes one byte (Owner's Handbook p. 218 lists the two-byte
    /// instructions, but not `GSB .n`, which measured as two bytes on an original
    /// HP-15C, 2026-12-12, check 45 in `docs/checks-round3.md`).
    pub fn bytes(self) -> u8 {
        match self {
            Op::Label(l) | Op::Gto(Target::Label(l)) | Op::Gsb(Target::Label(l)) => {
                if l.is_dotted() { 2 } else { 1 }
            }
            Op::SetFlag(_)
            | Op::ClearFlag(_)
            | Op::TestFlag(_)
            | Op::Format(..)
            | Op::StoArith(..)
            | Op::RclArith(..)
            | Op::StoMatrix(_)
            | Op::Solve(_)
            | Op::Integrate(_)
            | Op::StoUser(_)
            | Op::RclUser(_)
            | Op::StoRowCol(ElementArg::Indirect)
            | Op::RclRowCol(ElementArg::Indirect)
            | Op::Matrix(_) => 2,
            Op::Exchange(r) | Op::Dse(r) | Op::Isg(r) => match r {
                RegArg::Direct(reg) if (2..20).contains(&reg.index()) => 2,
                _ => 1,
            },
            op if op.is_programmable() => 1,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;

    fn reg(n: u8) -> RegArg {
        RegArg::Direct(Reg::numbered(Digit::new(n).unwrap()))
    }

    fn dotted(n: u8) -> RegArg {
        RegArg::Direct(Reg::dotted(Digit::new(n).unwrap()))
    }

    #[test]
    fn label_try_from_u8_takes_the_25_indices() {
        for n in 0..25 {
            assert_eq!(Label::try_from(n), Ok(Label::from_index(n).unwrap()));
        }
        assert_eq!(
            Label::try_from(30).unwrap_err().to_string(),
            "invalid label index 30"
        );
        assert!(Label::try_from(25).is_err());
    }

    fn label(n: u8) -> Label {
        Label::from_index(n).unwrap()
    }

    fn shown(op: Op) -> String {
        op.listing().unwrap().to_string()
    }

    #[test]
    fn listing_table() {
        use ArithOp::*;
        let ind = RegArg::Direct(Reg::I);
        let cases: Vec<(Op, &str)> = vec![
            (Op::Digit(Digit::D2), " 2"),
            (Op::DecimalPoint, "48"),
            (Op::Eex, "26"),
            (Op::Chs, "16"),
            (Op::Enter, "36"),
            (Op::Arith(Add), "40"),
            (Op::Arith(Sub), "30"),
            (Op::Arith(Mul), "20"),
            (Op::Arith(Div), "10"),
            (Op::SwapXY, "34"),
            (Op::RollDown, "33"),
            (Op::RollUp, "43 33"),
            (Op::ClearX, "43 35"),
            (Op::LastX, "43 36"),
            (Op::Sto(reg(0)), "44  0"),
            (Op::Sto(dotted(3)), "44 .3"),
            (Op::Sto(ind), "44 25"),
            (Op::Sto(RegArg::Indirect), "44 24"),
            (Op::StoArith(Add, reg(1)), "44,40, 1"),
            (Op::StoArith(Div, dotted(9)), "44,10,.9"),
            (Op::Rcl(reg(7)), "45  7"),
            (Op::RclArith(Mul, reg(1)), "45,20, 1"),
            (Op::RclArith(Div, reg(1)), "45,10, 1"),
            (Op::RclArith(Sub, ind), "45,30,25"),
            (Op::Monadic(MonadicFn::Sqrt), "11"),
            (Op::Monadic(MonadicFn::Square), "43 11"),
            (Op::Monadic(MonadicFn::Exp), "12"),
            (Op::Monadic(MonadicFn::Ln), "43 12"),
            (Op::Monadic(MonadicFn::Exp10), "13"),
            (Op::Monadic(MonadicFn::Log10), "43 13"),
            (Op::Monadic(MonadicFn::Reciprocal), "15"),
            (Op::Monadic(MonadicFn::Abs), "43 16"),
            (Op::Monadic(MonadicFn::Int), "43 44"),
            (Op::Monadic(MonadicFn::Frac), "42 44"),
            (Op::Monadic(MonadicFn::Round), "43 34"),
            (Op::Monadic(MonadicFn::Sin), "23"),
            (Op::Monadic(MonadicFn::Cos), "24"),
            (Op::Monadic(MonadicFn::Tan), "25"),
            (Op::Monadic(MonadicFn::Asin), "43 23"),
            (Op::Monadic(MonadicFn::Acos), "43 24"),
            (Op::Monadic(MonadicFn::Atan), "43 25"),
            (Op::Monadic(MonadicFn::Sinh), "42,22,23"),
            (Op::Monadic(MonadicFn::Cosh), "42,22,24"),
            (Op::Monadic(MonadicFn::Tanh), "42,22,25"),
            (Op::Monadic(MonadicFn::Asinh), "43,22,23"),
            (Op::Monadic(MonadicFn::Acosh), "43,22,24"),
            (Op::Monadic(MonadicFn::Atanh), "43,22,25"),
            (Op::Monadic(MonadicFn::Factorial), "42  0"),
            (Op::Monadic(MonadicFn::ToHms), "42  2"),
            (Op::Monadic(MonadicFn::ToHours), "43  2"),
            (Op::Monadic(MonadicFn::ToRad), "42  3"),
            (Op::Monadic(MonadicFn::ToDeg), "43  3"),
            (Op::Dyadic(DyadicFn::Power), "14"),
            (Op::Dyadic(DyadicFn::Permutations), "42 40"),
            (Op::Dyadic(DyadicFn::Combinations), "43 40"),
            (Op::Percent, "43 14"),
            (Op::DeltaPercent, "43 15"),
            (Op::ToPolar, "43  1"),
            (Op::ToRect, "42  1"),
            (Op::Pi, "43 26"),
            (Op::Random, "42 36"),
            (Op::StoRandom, "44 36"),
            (Op::RclRandom, "45 36"),
            (Op::Stat(StatFn::Add), "49"),
            (Op::Stat(StatFn::Remove), "43 49"),
            (Op::Stat(StatFn::Clear), "42 32"),
            (Op::Stat(StatFn::Mean), "43  0"),
            (Op::Stat(StatFn::StdDev), "43 48"),
            (Op::Stat(StatFn::LinearRegression), "42 49"),
            (Op::Stat(StatFn::Estimate), "42 48"),
            (Op::Stat(StatFn::Recall), "45 49"),
            (Op::ClearReg, "42 34"),
            (
                Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2)),
                "42, 7, 2",
            ),
            (
                Op::Format(FormatKind::Sci, FormatArg::Number(Digit::D3)),
                "42, 8, 3",
            ),
            (
                Op::Format(FormatKind::Eng, FormatArg::Number(Digit::D4)),
                "42, 9, 4",
            ),
            (Op::SetAngle(AngleMode::Deg), "43  7"),
            (Op::SetAngle(AngleMode::Rad), "43  8"),
            (Op::SetAngle(AngleMode::Grad), "43  9"),
            (Op::Label(label(20)), "42,21,11"),
            (Op::Label(label(24)), "42,21,15"),
            (Op::Label(label(1)), "42,21, 1"),
            (Op::Label(label(11)), "42,21,.1"),
            (Op::Gto(Target::Label(label(20))), "22 11"),
            (Op::Gto(Target::Label(label(10))), "22 .0"),
            (Op::Gto(Target::Indirect), "22 25"),
            (Op::Gsb(Target::Label(label(3))), "32  3"),
            (Op::Solve(label(0)), "42,10, 0"),
            (Op::Solve(label(12)), "42,10,.2"),
            (Op::Solve(label(20)), "42,10,11"),
            (Op::Integrate(label(0)), "42,20, 0"),
            (Op::Integrate(label(12)), "42,20,.2"),
            (Op::Integrate(label(20)), "42,20,11"),
            (Op::Gsb(Target::Indirect), "32 25"),
            (Op::Rtn, "43 32"),
            (Op::RunStop, "31"),
            (Op::Pause, "42 31"),
            (Op::Test(Test::XLeY), "43 10"),
            (Op::Test(Test::XEqZero), "43 20"),
            (Op::Test(Test::XNeZero), "43,30, 0"),
            (Op::Test(Test::XGeY), "43,30, 9"),
            (Op::SetFlag(FlagArg::Number(Digit::D0)), "43, 4, 0"),
            (Op::ClearFlag(FlagArg::Number(Digit::D0)), "43, 5, 0"),
            (Op::TestFlag(FlagArg::Number(Digit::D0)), "43, 6, 0"),
            (Op::TestFlag(FlagArg::Indirect), "43, 6,25"),
            (Op::Exchange(reg(3)), "42, 4, 3"),
            (Op::Dse(reg(2)), "42, 5, 2"),
            (Op::Dse(ind), "42, 5,25"),
            (Op::Isg(RegArg::Indirect), "42, 6,24"),
            (Op::Dim(DimArg::Registers), "42,23,24"),
            (Op::RclDim(DimArg::Registers), "45,23,24"),
            (Op::Format(FormatKind::Fix, FormatArg::Indirect), "42, 7,25"),
            (Op::Format(FormatKind::Sci, FormatArg::Indirect), "42, 8,25"),
            (Op::Format(FormatKind::Eng, FormatArg::Indirect), "42, 9,25"),
            (Op::MakeComplex, "42 25"),
            (Op::SwapReIm, "42 30"),
            (Op::Dim(DimArg::Matrix(MatrixName::A)), "42,23,11"),
            (Op::Dim(DimArg::Matrix(MatrixName::E)), "42,23,15"),
            (Op::RclDim(DimArg::Matrix(MatrixName::B)), "45,23,12"),
            (Op::RclMatrix(MatrixName::C), "45,16,13"),
            (Op::StoMatrix(MatrixName::D), "44,16,14"),
            (Op::SetResult(MatrixName::C), "42,26,13"),
            (Op::StoResult, "44 26"),
            (Op::RclResult, "45 26"),
            (Op::Matrix(MatrixFn::ClearAll), "42,16, 0"),
            (Op::Matrix(MatrixFn::ResetIndices), "42,16, 1"),
            (Op::Matrix(MatrixFn::Determinant), "42,16, 9"),
        ];
        for (op, text) in cases {
            assert_eq!(shown(op), text, "{op:?}");
        }
    }

    #[test]
    fn non_programmable_ops_have_no_listing() {
        for op in [
            Op::Backspace,
            Op::ClearPrefix,
            Op::GotoLine(5),
            Op::ProgramMode,
            Op::SingleStep,
            Op::BackStep,
            Op::MemoryStatus,
            Op::ClearProgram,
            Op::UserMode,
            Op::ShowImaginary,
        ] {
            assert!(op.listing().is_none(), "{op:?}");
            assert!(!op.is_programmable());
            assert_eq!(op.bytes(), 0);
        }
        assert!(Op::Rtn.is_programmable());
    }

    #[test]
    fn two_byte_instructions() {
        let two = [
            Op::Label(label(10)),
            Op::Gto(Target::Label(label(19))),
            Op::SetFlag(FlagArg::Number(Digit::D1)),
            Op::ClearFlag(FlagArg::Indirect),
            Op::TestFlag(FlagArg::Number(Digit::D9)),
            Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2)),
            Op::Format(FormatKind::Sci, FormatArg::Number(Digit::D0)),
            Op::Format(FormatKind::Eng, FormatArg::Number(Digit::D9)),
            Op::Format(FormatKind::Sci, FormatArg::Indirect),
            Op::Gsb(Target::Label(label(10))),
            Op::Gsb(Target::Label(label(19))),
            Op::Exchange(reg(2)),
            Op::Dse(reg(9)),
            Op::Isg(dotted(0)),
            Op::Isg(dotted(9)),
            Op::StoArith(ArithOp::Add, reg(0)),
            Op::StoArith(ArithOp::Add, RegArg::Indirect),
            Op::RclArith(ArithOp::Div, RegArg::Direct(Reg::I)),
            Op::RclArith(ArithOp::Sub, dotted(4)),
            Op::StoMatrix(MatrixName::A),
            Op::StoMatrix(MatrixName::E),
            Op::Matrix(MatrixFn::ClearAll),
            Op::Matrix(MatrixFn::Determinant),
            Op::Solve(label(0)),
            Op::Solve(label(12)),
            Op::Solve(label(24)),
            Op::Integrate(label(0)),
            Op::Integrate(label(12)),
            Op::Integrate(label(24)),
        ];
        for op in two {
            assert_eq!(op.bytes(), 2, "{op:?}");
        }
    }

    #[test]
    fn one_byte_instructions() {
        let one = [
            Op::Label(label(9)),
            Op::Label(label(20)),
            Op::Gto(Target::Label(label(9))),
            Op::Gto(Target::Label(label(24))),
            Op::Gto(Target::Indirect),
            Op::Gsb(Target::Label(label(9))),
            Op::Gsb(Target::Indirect),
            Op::Exchange(reg(0)),
            Op::Exchange(reg(1)),
            Op::Dse(RegArg::Direct(Reg::I)),
            Op::Isg(RegArg::Indirect),
            Op::Sto(dotted(5)),
            Op::Rcl(reg(9)),
            Op::Sto(RegArg::Indirect),
            Op::StoRandom,
            Op::RclRandom,
            Op::Digit(Digit::D3),
            Op::Rtn,
            Op::RunStop,
            Op::Pause,
            Op::Test(Test::XEqY),
            Op::Dim(DimArg::Registers),
            Op::RclDim(DimArg::Registers),
            Op::MakeComplex,
            Op::SwapReIm,
            Op::Monadic(MonadicFn::Asinh),
            Op::Stat(StatFn::Estimate),
            Op::Dim(DimArg::Matrix(MatrixName::B)),
            Op::RclDim(DimArg::Matrix(MatrixName::B)),
            Op::RclMatrix(MatrixName::B),
            Op::SetResult(MatrixName::B),
            Op::StoResult,
            Op::RclResult,
        ];
        for op in one {
            assert_eq!(op.bytes(), 1, "{op:?}");
        }
    }

    #[test]
    fn matrix_function_digits() {
        for n in 0..=9 {
            let d = Digit::new(n).unwrap();
            assert_eq!(MatrixFn::from_digit(d).digit(), d);
        }
    }

    #[test]
    fn label_constructors() {
        assert_eq!(Label::numbered(Digit::D9).index(), 9);
        assert_eq!(Label::dotted(Digit::D0).index(), 10);
        assert_eq!(Label::dotted(Digit::D9).index(), 19);
        assert_eq!(Label::A.index(), 20);
        assert_eq!(Label::E.index(), 24);
        assert_eq!(Label::from_index(24), Some(Label::E));
        assert!(Label::from_index(25).is_none());
    }

    #[test]
    fn tests_hold() {
        let r = |n: u64| Real::from_scaled(false, n, 0);
        let neg = Real::from_scaled(true, 2, 0);
        let (one, two) = (r(1), r(2));
        let zero = Real::ZERO;
        assert!(Test::XLeY.holds(one, two) && Test::XLeY.holds(one, one));
        assert!(!Test::XLeY.holds(two, one));
        assert!(Test::XEqZero.holds(zero, two) && !Test::XEqZero.holds(one, zero));
        assert!(Test::XNeZero.holds(neg, zero) && !Test::XNeZero.holds(zero, zero));
        assert!(Test::XGtZero.holds(one, zero) && !Test::XGtZero.holds(zero, zero));
        assert!(Test::XLtZero.holds(neg, zero) && !Test::XLtZero.holds(zero, zero));
        assert!(Test::XGeZero.holds(zero, zero) && !Test::XGeZero.holds(neg, zero));
        assert!(Test::XLeZero.holds(zero, zero) && !Test::XLeZero.holds(one, zero));
        assert!(Test::XEqY.holds(two, two) && !Test::XEqY.holds(one, two));
        assert!(Test::XNeY.holds(one, two) && !Test::XNeY.holds(two, two));
        assert!(Test::XGtY.holds(two, one) && !Test::XGtY.holds(one, one));
        assert!(Test::XLtY.holds(neg, one) && !Test::XLtY.holds(one, one));
        assert!(Test::XGeY.holds(one, one) && !Test::XGeY.holds(neg, one));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_label_and_flag() {
        let l = Label::C;
        let json = serde_json::to_string(&l).unwrap();
        assert_eq!(serde_json::from_str::<Label>(&json).unwrap(), l);
        assert!(serde_json::from_str::<Label>("24").is_ok());
        assert!(serde_json::from_str::<Label>("25").is_err());
        assert!(serde_json::from_str::<Label>("255").is_err());

        for f in [
            FlagArg::Number(Digit::D9),
            FlagArg::Number(Digit::D0),
            FlagArg::Indirect,
        ] {
            let json = serde_json::to_string(&f).unwrap();
            assert_eq!(serde_json::from_str::<FlagArg>(&json).unwrap(), f);
        }
        assert!(serde_json::from_str::<FlagArg>(r#"{"Number":10}"#).is_err());
        assert!(serde_json::from_str::<FlagArg>(r#"{"Number":200}"#).is_err());

        let op = Op::TestFlag(FlagArg::Number(Digit::D3));
        let json = serde_json::to_string(&op).unwrap();
        assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), op);
        assert!(serde_json::from_str::<Op>(r#"{"SetFlag":{"Number":12}}"#).is_err());
    }

    #[test]
    fn lift_effect_table() {
        use ArithOp::Add;
        use LiftEffect::*;
        let ind = RegArg::Indirect;
        let flag = FlagArg::Number(Digit::D1);
        let disable = [
            Op::Enter,
            Op::ClearX,
            Op::Stat(StatFn::Add),
            Op::Stat(StatFn::Remove),
            Op::Backspace,
        ];
        let neutral = [
            Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2)),
            Op::Format(FormatKind::Sci, FormatArg::Number(Digit::D2)),
            Op::Format(FormatKind::Eng, FormatArg::Number(Digit::D2)),
            Op::Format(FormatKind::Fix, FormatArg::Indirect),
            Op::SetAngle(AngleMode::Rad),
            Op::GotoLine(5),
            Op::BackStep,
            Op::SingleStep,
            Op::MemoryStatus,
            Op::UserMode,
            Op::ShowImaginary,
            Op::ClearPrefix,
            Op::ClearReg,
            Op::Stat(StatFn::Clear),
            Op::Pause,
            Op::RunStop,
            Op::ProgramMode,
        ];
        let enable = [
            Op::Digit(Digit::D1),
            Op::DecimalPoint,
            Op::Eex,
            Op::Chs,
            Op::Arith(Add),
            Op::SwapXY,
            Op::RollDown,
            Op::RollUp,
            Op::LastX,
            Op::Sto(reg(1)),
            Op::Sto(ind),
            Op::StoArith(Add, reg(1)),
            Op::Rcl(reg(1)),
            Op::RclArith(Add, reg(1)),
            Op::Monadic(MonadicFn::Sin),
            Op::Dyadic(DyadicFn::Power),
            Op::Percent,
            Op::DeltaPercent,
            Op::ToPolar,
            Op::ToRect,
            Op::Pi,
            Op::Random,
            Op::StoRandom,
            Op::RclRandom,
            Op::Stat(StatFn::Mean),
            Op::Stat(StatFn::StdDev),
            Op::Stat(StatFn::LinearRegression),
            Op::Stat(StatFn::Estimate),
            Op::Stat(StatFn::Recall),
            Op::Label(label(1)),
            Op::Gto(Target::Indirect),
            Op::Gsb(Target::Indirect),
            Op::Solve(label(1)),
            Op::Integrate(label(1)),
            Op::Rtn,
            Op::Test(Test::XLeY),
            Op::SetFlag(flag),
            Op::ClearFlag(flag),
            Op::TestFlag(flag),
            Op::Exchange(reg(1)),
            Op::Dse(reg(1)),
            Op::Isg(reg(1)),
            Op::Dim(DimArg::Registers),
            Op::RclDim(DimArg::Registers),
            Op::MakeComplex,
            Op::SwapReIm,
            Op::ClearProgram,
            Op::Dim(DimArg::Matrix(MatrixName::A)),
            Op::RclDim(DimArg::Matrix(MatrixName::A)),
            Op::RclMatrix(MatrixName::A),
            Op::StoMatrix(MatrixName::A),
            Op::SetResult(MatrixName::A),
            Op::StoResult,
            Op::RclResult,
            Op::Matrix(MatrixFn::ClearAll),
            Op::Matrix(MatrixFn::ResetIndices),
            Op::Matrix(MatrixFn::Transpose),
        ];
        for (ops, effect) in [
            (&disable[..], Disable),
            (&neutral[..], Neutral),
            (&enable[..], Enable),
        ] {
            for op in ops {
                assert_eq!(op.lift_effect(), effect, "{op:?}");
            }
        }
    }
}
