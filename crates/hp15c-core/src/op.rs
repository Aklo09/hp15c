//! Fully decoded calculator instructions.

use crate::digit::Digit;
use crate::error::OutOfRange;
use crate::invariant::Invariant;
use crate::keys::Key;
use crate::matrix::MatrixName;
use crate::memory::Reg;
use crate::number::Real;
use std::cmp::Ordering;
use std::fmt;

/// A two-operand arithmetic operation: addition, subtraction, multiplication or division.
///
/// It is the operator of [`Op::Arith`] and of the register arithmetic [`Op::StoArith`]
/// and [`Op::RclArith`]. With `r` for the register, `Op::Arith` computes `Y op X`,
/// `Op::StoArith` computes `r op X` and `Op::RclArith` computes `X op r`, so subtraction
/// and division depend on the order.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// // `−` and `÷` take Y first: 2 ENTER 8 − is 2 − 8, not 8 − 2.
/// calc.press_keys("2 ENTER 8 -")?;
/// assert_eq!(calc.display().text, "-6.0000");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArithOp {
    /// `+`: addition.
    Add,
    /// `−`: subtraction.
    Sub,
    /// `×`: multiplication.
    Mul,
    /// `÷`: division. A zero divisor is Error 0.
    Div,
}

impl ArithOp {
    /// Each operator with the key that types it.
    const KEYS: [(ArithOp, Key); 4] = [
        (ArithOp::Add, Key::Add),
        (ArithOp::Sub, Key::Subtract),
        (ArithOp::Mul, Key::Multiply),
        (ArithOp::Div, Key::Divide),
    ];

    /// Returns the operator that a key types, or `None` for any other key.
    pub(crate) fn from_key(key: Key) -> Option<ArithOp> {
        ArithOp::KEYS
            .iter()
            .find_map(|&(op, k)| (k == key).then_some(op))
    }

    /// Returns the key that types the operator.
    pub(crate) fn key(self) -> Key {
        ArithOp::KEYS
            .iter()
            .find_map(|&(op, k)| (op == self).then_some(k))
            .or_invariant(Key::Add)
    }
}

/// The unit in which the trigonometric functions take and return angles.
///
/// The mode also sets the unit of the angle θ in [`Op::ToPolar`] and [`Op::ToRect`]. In
/// complex mode the trigonometric functions always use radians, and only those two still
/// follow the mode. The calculator starts in degrees. The keys `g 7`, `g 8` and `g 9`
/// select the mode ([`Op::SetAngle`]), and
/// [`Calculator::angle_mode`](crate::Calculator::angle_mode) returns it.
///
/// # Examples
///
/// ```
/// use hp15c_core::{AngleMode, Calculator};
///
/// let mut calc = Calculator::new();
/// assert_eq!(calc.angle_mode(), AngleMode::Deg);
/// // g 8 is RAD.
/// calc.press_keys("g 8")?;
/// assert_eq!(calc.angle_mode(), AngleMode::Rad);
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AngleMode {
    /// Degrees (`DEG`, g 7). This is the default.
    #[default]
    Deg,
    /// Radians (`RAD`, g 8).
    Rad,
    /// Grads (`GRD`, g 9).
    Grad,
}

impl AngleMode {
    /// All 3 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::AngleMode;
    ///
    /// assert_eq!(AngleMode::ALL.len(), 3);
    /// assert_eq!(AngleMode::ALL[0], AngleMode::Deg);
    /// assert_eq!(AngleMode::ALL.last(), Some(&AngleMode::Grad));
    /// ```
    pub const ALL: [AngleMode; 3] = [AngleMode::Deg, AngleMode::Rad, AngleMode::Grad];
}

/// A function of the number in X alone.
///
/// The result replaces X, the old X goes to LASTx, the rest of the stack stays as it is,
/// and stack lift is enabled. A function that is undefined for X, such as `LN` of 0, is
/// Error 0. A matrix descriptor in X is Error 1, except for `1/x`, which inverts the
/// matrix.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// calc.press_keys("9 sqrt")?;
/// assert_eq!(calc.display().text, "3.0000");
/// // LASTx holds the argument. g ENTER is LSTx.
/// calc.press_keys("g ENTER")?;
/// assert_eq!(calc.display().text, "9.0000");
///
/// // LN is g ex, and ln 0 is undefined.
/// calc.press_keys("0 g ex")?;
/// assert_eq!(calc.display().text, " Error  0");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MonadicFn {
    /// `√x`: the square root.
    Sqrt,
    /// `x²` (g √x): the square.
    Square,
    /// `eˣ`: e raised to the power X.
    Exp,
    /// `LN` (g eˣ): the natural logarithm.
    Ln,
    /// `10ˣ`: 10 raised to the power X.
    Exp10,
    /// `LOG` (g 10ˣ): the base-10 logarithm.
    Log10,
    /// `1/x`: the reciprocal. With a matrix descriptor in X it stores the inverse of the
    /// matrix in the result matrix, and X takes the descriptor of the result matrix.
    Reciprocal,
    /// `ABS` (g CHS): the absolute value.
    Abs,
    /// `INT` (g STO): the integer part, truncating toward zero.
    Int,
    /// `FRAC` (f STO): the fractional part, with the sign of X.
    Frac,
    /// `RND` (g x⇄y): round X to the number of digits the display shows.
    ///
    /// `FIX n` rounds to the decimals it shows, at most n, and a number that it shows in
    /// scientific form is rounded like `SCI n`. `SCI n` and `ENG n` round to n + 1
    /// significant digits, even where the display has room for only 7.
    Round,
    /// `SIN`: the sine of an angle, in the current angle mode outside complex mode.
    Sin,
    /// `COS`: the cosine of an angle, in the current angle mode outside complex mode.
    Cos,
    /// `TAN`: the tangent of an angle, in the current angle mode outside complex mode.
    Tan,
    /// `SIN⁻¹` (g SIN): the arc sine, an angle in the current angle mode outside complex
    /// mode.
    Asin,
    /// `COS⁻¹` (g COS): the arc cosine, an angle in the current angle mode outside
    /// complex mode.
    Acos,
    /// `TAN⁻¹` (g TAN): the arc tangent, an angle in the current angle mode outside
    /// complex mode.
    Atan,
    /// `HYP SIN` (f GTO SIN): the hyperbolic sine.
    Sinh,
    /// `HYP COS` (f GTO COS): the hyperbolic cosine.
    Cosh,
    /// `HYP TAN` (f GTO TAN): the hyperbolic tangent.
    Tanh,
    /// `HYP⁻¹ SIN` (g GTO SIN): the inverse hyperbolic sine.
    Asinh,
    /// `HYP⁻¹ COS` (g GTO COS): the inverse hyperbolic cosine.
    Acosh,
    /// `HYP⁻¹ TAN` (g GTO TAN): the inverse hyperbolic tangent.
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

impl MonadicFn {
    /// All 28 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::MonadicFn;
    ///
    /// assert_eq!(MonadicFn::ALL.len(), 28);
    /// assert_eq!(MonadicFn::ALL[0], MonadicFn::Sqrt);
    /// assert_eq!(MonadicFn::ALL.last(), Some(&MonadicFn::ToDeg));
    /// ```
    pub const ALL: [MonadicFn; 28] = [
        MonadicFn::Sqrt,
        MonadicFn::Square,
        MonadicFn::Exp,
        MonadicFn::Ln,
        MonadicFn::Exp10,
        MonadicFn::Log10,
        MonadicFn::Reciprocal,
        MonadicFn::Abs,
        MonadicFn::Int,
        MonadicFn::Frac,
        MonadicFn::Round,
        MonadicFn::Sin,
        MonadicFn::Cos,
        MonadicFn::Tan,
        MonadicFn::Asin,
        MonadicFn::Acos,
        MonadicFn::Atan,
        MonadicFn::Sinh,
        MonadicFn::Cosh,
        MonadicFn::Tanh,
        MonadicFn::Asinh,
        MonadicFn::Acosh,
        MonadicFn::Atanh,
        MonadicFn::Factorial,
        MonadicFn::ToHms,
        MonadicFn::ToHours,
        MonadicFn::ToRad,
        MonadicFn::ToDeg,
    ];
}

/// A function of Y and X that drops the stack like `+`, `−`, `×` and `÷`.
///
/// The result replaces X, Y takes Z, Z takes T, T keeps its value, and LASTx takes the
/// old X. A matrix descriptor in X or Y is Error 1, except for the matrix forms of `Py,x`
/// and `Cy,x`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// // 2 ENTER 10 yx is 2 raised to the power 10.
/// calc.press_keys("2 ENTER 1 0 yx")?;
/// assert_eq!(calc.display().text, "1,024.0000");
///
/// // 5 ENTER 2 g + is Cy,x: the ways to choose 2 of 5 items.
/// calc.press_keys("5 ENTER 2 g +")?;
/// assert_eq!(calc.display().text, "10.0000");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DyadicFn {
    /// `yˣ`: Y raised to the power X. It is Error 0 if Y is 0 and X is not positive, and,
    /// outside complex mode, if Y is negative and X is not an integer.
    Power,
    /// `Py,x` (f +): the number of permutations of Y items taken X at a time.
    ///
    /// It is Error 0 unless Y and X are whole numbers below 10¹⁰ with X no larger than Y.
    /// With a matrix descriptor in X it is instead the complex-matrix transform of the
    /// Owner's Handbook (pp. 160 to 166): the matrix `ZC` (`m × 2n`, each complex element
    /// in two adjacent columns) becomes the partitioned form ZP (`2m × n`, real parts
    /// above imaginary parts). The matrix needs an even number of columns, or it is Error
    /// 11. The stack and LASTx do not change.
    Permutations,
    /// `Cy,x` (g +): the number of combinations of Y items taken X at a time.
    ///
    /// It is Error 0 unless Y and X are whole numbers below 10¹⁰ with X no larger than Y.
    /// With a matrix descriptor in X it is instead the inverse transform of `Py,x`: the
    /// partitioned form ZP (`2m × n`) becomes ZC (`m × 2n`). The matrix needs an even
    /// number of rows, or it is Error 11. The stack and LASTx do not change.
    Combinations,
}

impl DyadicFn {
    /// All 3 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::DyadicFn;
    ///
    /// assert_eq!(DyadicFn::ALL.len(), 3);
    /// assert_eq!(DyadicFn::ALL[0], DyadicFn::Power);
    /// assert_eq!(DyadicFn::ALL.last(), Some(&DyadicFn::Combinations));
    /// ```
    pub const ALL: [DyadicFn; 3] = [
        DyadicFn::Power,
        DyadicFn::Permutations,
        DyadicFn::Combinations,
    ];
}

/// A statistics operation on the sums that `Σ+` keeps in R2 to R7.
///
/// R2 to R7 hold, in this order, the count n, Σx, Σx², Σy, Σy² and Σxy. Every operation
/// needs R7 to be allocated, or it is Error 3, and, except for `CLEAR Σ`, which
/// overwrites them, a matrix descriptor in one of those registers is Error 1. Operations
/// that read X or Y also give Error 1 for a descriptor there.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Real, StackRegister, Value};
///
/// let mut calc = Calculator::new();
/// // Enter the points (x, y) = (2, 4) and (6, 8): y ENTER x Σ+.
/// calc.press_keys("4 ENTER 2 S+ 8 ENTER 6 S+")?;
/// // The means (g 0) are x̄ = 4 in X and ȳ = 6 in Y.
/// calc.press_keys("g 0")?;
/// assert_eq!(calc.stack(StackRegister::X), Value::Number(Real::from(4_u8)));
/// assert_eq!(calc.stack(StackRegister::Y), Value::Number(Real::from(6_u8)));
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StatFn {
    /// `Σ+`: add the pair (X, Y) to the sums.
    ///
    /// LASTx takes the old X, X becomes the new count n, and stack lift is disabled.
    Add,
    /// `Σ−` (g Σ+): remove the pair (X, Y) from the sums.
    ///
    /// The stack changes as for [`StatFn::Add`].
    Remove,
    /// `CLEAR Σ` (f GSB): zero R2 to R7 and the real X, Y, Z and T.
    ///
    /// The imaginary stack and LASTx are left alone.
    Clear,
    /// `x̄` (g 0): put the mean of x in X and the mean of y in Y.
    ///
    /// The stack lifts twice if lift is enabled and once if not. It is Error 2 if n is 0.
    Mean,
    /// `s` (g .): put the sample standard deviation of x in X and that of y in Y, with
    /// divisor n − 1.
    ///
    /// The stack lifts as for [`StatFn::Mean`]. It is Error 2 if n is 1 or less, and also
    /// when rounding makes n Σx² − (Σx)² or n Σy² − (Σy)² negative, which can happen for
    /// nearly equal values.
    StdDev,
    /// `L.R.` (f Σ+): put the intercept of the least-squares line in X and its slope in
    /// Y.
    ///
    /// The stack lifts as for [`StatFn::Mean`]. It is Error 2 if n is 1 or less or all x
    /// are equal.
    LinearRegression,
    /// `ŷ,r` (f .): put the estimate ŷ of y at X in X and the correlation coefficient r
    /// in Y.
    ///
    /// LASTx takes the old X and the stack lifts once. It is Error 2 under the conditions
    /// of [`StatFn::LinearRegression`], and if all y are equal.
    Estimate,
    // The keycodes `45 49` are inferred, not shown in any Handbook listing.
    /// `RCL Σ+`: copy Σx (R3) into X and Σy (R5) into Y.
    ///
    /// The stack lifts twice if lift is enabled and once if not (Owner's Handbook p. 50).
    Recall,
}

impl StatFn {
    /// All 8 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::StatFn;
    ///
    /// assert_eq!(StatFn::ALL.len(), 8);
    /// assert_eq!(StatFn::ALL[0], StatFn::Add);
    /// assert_eq!(StatFn::ALL.last(), Some(&StatFn::Recall));
    /// ```
    pub const ALL: [StatFn; 8] = [
        StatFn::Add,
        StatFn::Remove,
        StatFn::Clear,
        StatFn::Mean,
        StatFn::StdDev,
        StatFn::LinearRegression,
        StatFn::Estimate,
        StatFn::Recall,
    ];
}

/// The ten matrix functions of `f MATRIX n`, with `n` from 0 to 9.
///
/// `MATRIX 0` and `MATRIX 1` set up the matrices and the row and column numbers.
/// `MATRIX 2` and `MATRIX 3` convert a complex matrix between its partitioned form ZP and
/// the form Z̃ that complex arithmetic needs (Owner's Handbook pp. 164 to 166).
/// `MATRIX 4` to `MATRIX 9` are the transpose, `YᵀX`, the residual, the norms and the
/// determinant.
///
/// The functions that store a matrix put it in the result matrix, which [`Op::SetResult`]
/// designates. A function that needs a matrix and finds a number is Error 11, and one
/// whose result does not fit the register pool is Error 10. Nothing changes when a
/// function fails.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Digit, MatrixFn, MatrixName, Real};
///
/// // MATRIX 0 dimensions every matrix 0 × 0.
/// assert_eq!(MatrixFn::ClearAll.digit(), Digit::D0);
/// assert_eq!(MatrixFn::from_digit(Digit::D9), MatrixFn::Determinant);
///
/// let mut calc = Calculator::new();
/// // A is 1 × 1 with the element 5 (f DIM A, then 5 STO MATRIX A), and MATRIX 9 is the
/// // determinant of the matrix whose descriptor RCL MATRIX A recalls.
/// calc.press_keys("1 ENTER 1 f SIN sqrt 5 STO CHS sqrt")?;
/// calc.press_keys("RCL CHS sqrt f CHS 9")?;
/// assert_eq!(calc.display().text, "5.0000");
/// assert_eq!(calc.matrix(MatrixName::A).get(1, 1), Some(Real::from(5_u8)));
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MatrixFn {
    /// `MATRIX 0`: dimension all five matrices 0 × 0.
    ClearAll,
    /// `MATRIX 1`: store 1 in R0 and R1, the row and column numbers.
    ResetIndices,
    /// `MATRIX 2`: transform the partitioned form ZP of the matrix in X into Z̃, in
    /// place.
    ///
    /// ZP is `2m × n` with the real parts above the imaginary parts, and Z̃ is `2m × 2n`,
    /// `[[X, −Y], [Y, X]]`. The matrix needs an even number of rows, or it is Error 11,
    /// and the doubled matrix must fit the pool, or it is Error 10. The descriptor stays
    /// in X, and the stack and LASTx do not change.
    PartitionedToTilde,
    /// `MATRIX 3`: transform Z̃ (`2m × 2n`) of the matrix in X back into ZP (`2m × n`),
    /// in place.
    ///
    /// The matrix needs an even number of columns, or it is Error 11. The stack and LASTx
    /// do not change.
    TildeToPartitioned,
    /// `MATRIX 4`: transpose the matrix in X, in place.
    ///
    /// The stack and LASTx do not change.
    Transpose,
    /// `MATRIX 5`: store the transpose of Y times X, `YᵀX`, in the result matrix.
    ///
    /// Y and X must be matrices with the same number of rows, and the result matrix must
    /// be neither of them, or it is Error 11. The stack drops as for a two-number
    /// function, and X holds the descriptor of the result matrix.
    TransposeMultiply,
    /// `MATRIX 6`: store the residual `R − YX` in the result matrix `R`.
    ///
    /// Y and X must be matrices, with as many columns in Y as rows in X, and `R` must
    /// already have as many rows as Y and as many columns as X and be neither of them, or
    /// it is Error 11. The stack drops as for a two-number function, and X holds the
    /// descriptor of `R`.
    Residual,
    /// `MATRIX 7`: replace X with the row norm of the matrix in X, the largest sum of the
    /// absolute values of one row.
    ///
    /// LASTx takes the descriptor. With a number in X nothing is an error: LASTx takes X,
    /// X is unchanged and a running program skips its next line (Owner's Handbook p.
    /// 177).
    RowNorm,
    /// `MATRIX 8`: replace X with the Frobenius norm of the matrix in X, the square root
    /// of the sum of the squares of its elements.
    ///
    /// LASTx and a number in X are treated as for [`MatrixFn::RowNorm`].
    FrobeniusNorm,
    /// `MATRIX 9`: replace X with the determinant of the square matrix in X.
    ///
    /// A matrix that is not square is Error 11.
    ///
    /// The LU decomposition of the matrix goes into the result matrix, which is
    /// redimensioned `n × n`, and LASTx takes the descriptor. A matrix that is already in
    /// LU form is used as it is and copied into the result matrix.
    Determinant,
}

impl MatrixFn {
    /// All 10 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::MatrixFn;
    ///
    /// assert_eq!(MatrixFn::ALL.len(), 10);
    /// assert_eq!(MatrixFn::ALL[0], MatrixFn::ClearAll);
    /// assert_eq!(MatrixFn::ALL.last(), Some(&MatrixFn::Determinant));
    /// ```
    pub const ALL: [MatrixFn; 10] = [
        MatrixFn::ClearAll,
        MatrixFn::ResetIndices,
        MatrixFn::PartitionedToTilde,
        MatrixFn::TildeToPartitioned,
        MatrixFn::Transpose,
        MatrixFn::TransposeMultiply,
        MatrixFn::Residual,
        MatrixFn::RowNorm,
        MatrixFn::FrobeniusNorm,
        MatrixFn::Determinant,
    ];
}

impl MatrixFn {
    /// Each function with the digit of `MATRIX n` that selects it.
    const DIGITS: [(MatrixFn, Digit); 10] = [
        (MatrixFn::ClearAll, Digit::D0),
        (MatrixFn::ResetIndices, Digit::D1),
        (MatrixFn::PartitionedToTilde, Digit::D2),
        (MatrixFn::TildeToPartitioned, Digit::D3),
        (MatrixFn::Transpose, Digit::D4),
        (MatrixFn::TransposeMultiply, Digit::D5),
        (MatrixFn::Residual, Digit::D6),
        (MatrixFn::RowNorm, Digit::D7),
        (MatrixFn::FrobeniusNorm, Digit::D8),
        (MatrixFn::Determinant, Digit::D9),
    ];

    /// Returns the function that `MATRIX n` runs for the digit `n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, MatrixFn};
    ///
    /// assert_eq!(MatrixFn::from_digit(Digit::D4), MatrixFn::Transpose);
    /// ```
    pub fn from_digit(d: Digit) -> MatrixFn {
        MatrixFn::DIGITS
            .iter()
            .find_map(|&(f, digit)| (digit == d).then_some(f))
            .or_invariant(MatrixFn::Determinant)
    }

    /// Returns the digit `n` that selects the function in `MATRIX n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, MatrixFn};
    ///
    /// assert_eq!(MatrixFn::FrobeniusNorm.digit(), Digit::D8);
    /// ```
    pub fn digit(self) -> Digit {
        MatrixFn::DIGITS
            .iter()
            .find_map(|&(f, digit)| (f == self).then_some(digit))
            .or_invariant(Digit::D0)
    }
}

/// One complete instruction, as the key parser produces it.
///
/// An `Op` is a plain value: it carries all its arguments (such as the register of a
/// `STO`) and does not depend on calculator state, so it can be stored as a program line.
/// [`Calculator::program_lines`](crate::Calculator::program_lines) returns a program as a
/// slice of `Op`s. The `Display` implementation writes the name of the instruction,
/// [`Op::keys`] gives the keys that type it, and [`Op::listing`] gives the keycodes of
/// its program line.
///
/// The summary of most variants starts with the name of the instruction as the keys print
/// it, and gives the keys that type it in brackets where the name does not show them.
///
/// The enum is `#[non_exhaustive]`: new instructions can be added without a breaking
/// change, so a `match` on it needs a wildcard arm.
///
/// # Examples
///
/// ```
/// use hp15c_core::{ArithOp, Digit, Op, Reg};
///
/// // STO + 1 adds X to R1.
/// let op = Op::StoArith(ArithOp::Add, Reg::numbered(Digit::D1).into());
/// assert_eq!(op.to_string(), "STO + 1");
/// // It takes two bytes of program memory, and it can be a program line.
/// assert_eq!(op.bytes(), 2);
/// assert!(op.is_programmable());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Op {
    /// A digit key (0 to 9) during number entry.
    Digit(Digit),
    /// The decimal point key during number entry.
    DecimalPoint,
    /// `EEX`: start the exponent of the number being entered.
    Eex,
    /// `CHS`: negate the number being entered, its exponent after EEX, or X.
    ///
    /// When X holds a matrix descriptor, every element of that matrix is negated in place
    /// and the stack and LASTx do not change (Owner's Handbook p. 148).
    Chs,
    /// `←`: delete the last character entered, or clear X when nothing is being entered.
    ///
    /// Not programmable. Stack lift is disabled once X is cleared; while digits remain,
    /// the flag is unchanged. In program mode it deletes the current program line.
    Backspace,
    /// `ENTER`: copy X into Y, lifting the stack, and disable stack lift.
    Enter,
    /// `+`, `−`, `×` or `÷`: combine Y and X into X.
    ///
    /// The stack drops and LASTx takes the old X. A division by zero is Error 0. When X
    /// or Y holds a matrix descriptor the operation is a matrix operation (Owner's
    /// Handbook pp. 147 to 158): the result is stored in the result matrix, which is
    /// redimensioned, and X takes its descriptor. It is Error 11 if the sizes do not
    /// conform. With two matrices, it is also Error 11 if the result matrix is X or Y for
    /// `×`, or X for `÷`. It is Error 10 if the result does not fit the register pool. It
    /// is Error 0 for a division by a scalar zero, or by a matrix in LU form with a 0 on
    /// its diagonal. A singular matrix is not an error: its zero pivot is replaced by a
    /// tiny number.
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
    // Storing a descriptor in a matrix element is Error 1: unverified on an original
    // HP-15C.
    /// `STO r`: store X in a register or a matrix element.
    ///
    /// [`RegArg`] says which places `r` can name and how naming one fails. A register
    /// keeps a matrix descriptor as it is, but a matrix element holds a number only, so
    /// storing a descriptor in one is Error 1. Error 3 if the register is not allocated.
    Sto(RegArg),
    /// `STO + r` and the other three forms: store `r op X` in `r`.
    ///
    /// X and LASTx are unchanged. It is Error 1 if `r` or X holds a matrix descriptor,
    /// and Error 0 for a division by zero.
    StoArith(ArithOp, RegArg),
    /// `RCL r`: recall a register or a matrix element into X.
    ///
    /// A register can hold a matrix descriptor, which is recalled as it is.
    Rcl(RegArg),
    /// The "User" form of `STO A` to `STO E` and `STO (i)`: store X as [`Op::Sto`] does,
    /// then move the row and column numbers in R0 and R1 on to the next element of the
    /// matrix.
    ///
    /// USER mode on the keyboard (Owner's Handbook pp. 144 and 176) keys in this
    /// instruction instead of the plain `STO`, and a program lists it with `u` after the
    /// line number. The column number grows by one, the row number grows by one after the
    /// last column and the column number goes back to 1, and after the last element both
    /// go back to 1, which makes a running program skip its next line. R0 and R1 do not
    /// move when the register is not a matrix element, as for `(i)` with a number in I.
    StoUser(ElementArg),
    /// The "User" form of `RCL A` to `RCL E` and `RCL (i)`: recall as [`Op::Rcl`] does,
    /// then move R0 and R1 as [`Op::StoUser`] does.
    RclUser(ElementArg),
    /// `STO g A` to `STO g E` and `STO g (i)`: store the number in Z in the element of
    /// the matrix at row Y and column X.
    ///
    /// The row and column are the absolute values of the integer parts of Y and X. The
    /// stack drops twice, so X is the stored value and Y, Z and T hold T. LASTx does not
    /// change (Owner's Handbook pp. 146 and 176).
    ///
    /// It is Error 3 if the matrix has no such element, and Error 1 if X, Y or Z holds a
    /// matrix descriptor. With a number in I, `(i)` is register (i) as for [`Op::Sto`]: Y
    /// and X are consumed but ignored, even if they hold descriptors, and Z may then be a
    /// descriptor.
    StoRowCol(ElementArg),
    /// `RCL g A` to `RCL g E` and `RCL g (i)`: recall the element of the matrix at row Y
    /// and column X.
    ///
    /// The row and column are the absolute values of the integer parts of Y and X. They
    /// are lost: X takes the element, Y takes Z, Z takes T and T keeps its value, as
    /// after a two-number function. LASTx does not change.
    ///
    /// It is Error 3 if the matrix has no such element, and Error 1 if X or Y holds a
    /// matrix descriptor. With a number in I, `(i)` is register (i) as for [`Op::Rcl`]: Y
    /// and X are consumed but ignored.
    RclRowCol(ElementArg),
    // LASTx does not change: measured on an original HP-15C, issue 11.
    /// `RCL + r` and the other three forms: replace X with `X op r`.
    ///
    /// LASTx does not change. It is Error 1 if `r` or X holds a matrix descriptor, and
    /// Error 0 for a division by zero.
    RclArith(ArithOp, RegArg),
    /// A function of X alone, such as `SIN` or `LN`: see [`MonadicFn`].
    Monadic(MonadicFn),
    /// A function of Y and X that drops the stack, such as `yˣ`: see [`DyadicFn`].
    Dyadic(DyadicFn),
    /// `%` (g yˣ): replace X with Y × X / 100, keeping Y.
    ///
    /// The stack does not drop. LASTx takes the old X.
    Percent,
    /// `Δ%` (g 1/x): replace X with 100 × (X − Y) / Y, keeping Y.
    ///
    /// The stack does not drop. LASTx takes the old X. It is Error 0 if Y is 0.
    DeltaPercent,
    /// `→P` (g 1): convert the rectangular pair (x in X, y in Y) to polar, r in X and θ
    /// in Y.
    ///
    /// θ is in the current angle mode, from −180° (excluded) to 180° before rounding; a
    /// point just below the negative x axis rounds to −180°. LASTx takes the old X. In
    /// complex mode the complex number in X is converted instead, with r in real X and θ
    /// in imaginary X.
    ToPolar,
    /// `→R` (f 1): convert the polar pair (r in X, θ in Y) to rectangular, x in X and y
    /// in Y.
    ///
    /// θ is in the current angle mode. LASTx takes the old X. In complex mode the complex
    /// number in X, with r in real X and θ in imaginary X, is converted instead.
    ToRect,
    /// `π` (g EEX): recall π into X.
    Pi,
    /// `RAN#` (f ENTER): recall the next pseudo-random number, in [0, 1), into X.
    Random,
    /// `STO RAN#`: seed the random number generator from X.
    ///
    /// It is Error 1 if X holds a matrix descriptor.
    StoRandom,
    /// `RCL RAN#`: recall the seed of the generator, as a fraction, into X.
    RclRandom,
    /// A statistics operation such as `Σ+`: see [`StatFn`].
    Stat(StatFn),
    /// `CLEAR REG` (f x⇄y): set every allocated storage register, and I, to zero.
    ClearReg,
    /// `CLEAR PREFIX` (f ←): show all ten digits of the mantissa of X until the next key.
    ///
    /// It changes neither the stack nor the registers. It ends the number being entered
    /// but leaves stack lift as it was. Not programmable.
    ClearPrefix,
    /// `FIX`, `SCI` or `ENG` (f 7, f 8, f 9): set the display notation and its digit
    /// count.
    ///
    /// The digit count is a digit from 0 to 9, or with `I` it comes from register I: the
    /// integer part of I, limited to −6 to 9. A count below 0 shows as 0 digits but is
    /// kept for [`Op::Integrate`], which takes the uncertainty of the integral from it.
    /// It is Error 1 if I holds a matrix descriptor.
    Format(FormatKind, FormatArg),
    /// `DEG`, `RAD` or `GRD` (g 7, g 8, g 9): set the angle mode.
    SetAngle(AngleMode),
    /// `LBL` (f SST): mark a program line with a label.
    ///
    /// A running program does nothing at this line. A program may carry the same label
    /// twice, and a branch goes to the first one it meets.
    Label(Label),
    /// `GTO` label, or `GTO I`: continue the program at a label.
    ///
    /// The search for the label starts at the line after the current one, wraps through
    /// line 000 and ends at the current line itself. It is Error 4 if the label is not in
    /// the program. [`Target::Indirect`] says what `I` names.
    ///
    /// From the keyboard in Run mode, `GTO` only moves the program position to the label,
    /// and clears the pending subroutine returns.
    Gto(Target),
    /// `GSB` label, or `GSB I`: run the subroutine at a label and return after it.
    ///
    /// The label is found as for [`Op::Gto`]. A running program remembers the line after
    /// the `GSB` as a return, and up to 7 returns can be pending: it is Error 5 if there
    /// is no room for another. The subroutine ends at an [`Op::Rtn`], which goes back to
    /// the remembered line.
    ///
    /// From the keyboard in Run mode, `GSB` clears the pending returns and starts the
    /// program at the label, and the `RTN` that ends the subroutine stops it.
    Gsb(Target),
    // An error inside the subroutine keeps the SOLVE: measured on an original HP-15C,
    // 2026-12-09.
    /// `SOLVE` label (f ÷, then the label): find a root of f(x) = 0, where f is the
    /// subroutine at the label.
    ///
    /// The search starts from the estimates in Y and X. The label cannot be `I`. The
    /// instruction is programmable and takes two bytes (Owner's Handbook Section 13 and
    /// Appendix D).
    ///
    /// Before each run of the subroutine, x fills X, Y, Z and T of the real stack, and
    /// the subroutine returns f(x) in X. In complex mode f(x) is the real part of X. A
    /// matrix descriptor in X when the subroutine returns is Error 1.
    ///
    /// When the search ends:
    ///
    /// - X is the root, or with no root the estimate with the smallest |f|.
    /// - Y is the previous estimate, Z is f(X), and T is what the last run left in Y.
    /// - LASTx is whatever the subroutine left, and stack lift is enabled.
    ///
    /// A root continues the program at the next line. From the keyboard the program stops
    /// and X shows. With no root, a keyboard SOLVE shows Error 8 with the stack as above,
    /// and a program line skips the next line with no error (p. 192).
    ///
    /// A program line uses one pending return and each run of the subroutine another; a
    /// keyboard SOLVE uses none of its own. While it works, the SOLVE holds 5 free
    /// registers of the pool.
    ///
    /// Before it starts, the SOLVE checks the following, in this order. If a check fails,
    /// nothing changes.
    ///
    /// - Error 7 for a SOLVE program line inside a SOLVE.
    /// - Error 4 for a missing label.
    /// - Error 5 for no room on the return stack (program line only).
    /// - Error 10 for no room in the pool.
    /// - Error 1 for a matrix descriptor in X or Y.
    ///
    /// A keyboard SOLVE that passes these checks clears the return stack and drops any
    /// SOLVE or ∫ halted earlier, as a keyboard `GSB` clears the returns.
    ///
    /// An error inside the subroutine stops the program on the failing line and keeps the
    /// SOLVE, so `R/S` runs that line again and the SOLVE goes on. Only Error 1, a matrix
    /// descriptor in X at the subroutine's `RTN`, drops it.
    Solve(Label),
    // An error inside the subroutine keeps the ∫: *unverified* on an original HP-15C,
    // measured only for SOLVE.
    /// `∫` label (f ×, then the label): integrate the function that the subroutine at the
    /// label computes, from the limit in Y to the limit in X.
    ///
    /// The label cannot be `I`. The instruction is programmable and takes two bytes
    /// (Owner's Handbook Section 14 and Appendix E). Exchanging the limits changes the
    /// sign of the integral.
    ///
    /// Before each run of the subroutine, x fills X, Y, Z and T of the real stack, and
    /// the subroutine returns f(x) in X, as for [`Op::Solve`].
    ///
    /// When the integration ends:
    ///
    /// - X is the integral and Y its uncertainty.
    /// - Z is the limit that was in X and T is the limit that was in Y.
    /// - LASTx holds the latest approximation while the integration runs and the integral
    ///   at the end.
    /// - Stack lift is enabled.
    ///
    /// The uncertainty comes from the display format. `FIX n` gives each function value
    /// an absolute uncertainty of half a unit in the last decimal that `FIX n` shows of
    /// it, which is 0.5×10⁻ⁿ unless the number is too large for n decimals. `SCI n` and
    /// `ENG n` give a relative one. `FIX I` and the like with a negative I count down to
    /// n = −6.
    ///
    /// A program line continues at the next line; from the keyboard the program stops and
    /// X shows.
    ///
    /// A program line uses one pending return and each run of the subroutine another; a
    /// keyboard ∫ uses none of its own. While it works, the ∫ holds 23 free registers of
    /// the pool.
    ///
    /// Before it starts, the ∫ checks the following, in this order. If a check fails,
    /// nothing changes.
    ///
    /// - Error 7 for a ∫ program line inside a ∫.
    /// - Error 4 for a missing label.
    /// - Error 5 for no room on the return stack (program line only).
    /// - Error 10 for no room in the pool.
    /// - Error 1 for a matrix descriptor in X or Y.
    ///
    /// A keyboard ∫ that passes these checks clears the return stack and drops any SOLVE
    /// or ∫ halted earlier.
    ///
    /// An error inside the subroutine stops the program on the failing line and keeps the
    /// ∫, so `R/S` runs that line again and the ∫ goes on. Only Error 1, a matrix
    /// descriptor in X at the subroutine's `RTN`, drops it. A SOLVE can run inside the
    /// subroutine of a ∫ and a ∫ inside the subroutine of a SOLVE (Owner's Handbook pp.
    /// 193 and 203).
    Integrate(Label),
    /// `RTN` (g GSB): end the program, or return from a subroutine.
    ///
    /// A running program also acts as `RTN` after its last line. From the keyboard in Run
    /// mode, it moves to line 000 and clears the pending returns.
    Rtn,
    /// `R/S`: start or stop the program.
    RunStop,
    /// `PSE` (f R/S): pause about one second to show X.
    Pause,
    /// A conditional test (`x≤y`, `x=0` or `TEST n`): a running program runs the next
    /// line only if it holds, and skips it otherwise.
    ///
    /// See [`Test`].
    Test(Test),
    /// `SF n` (g 4): set a flag.
    ///
    /// Setting flag 8 turns complex mode on, which is Error 10 if the pool has no room
    /// for the imaginary stack. [`FlagArg`] says what `I` names.
    SetFlag(FlagArg),
    /// `CF n` (g 5): clear a flag.
    ///
    /// Clearing flag 8 turns complex mode off and discards the imaginary stack.
    ClearFlag(FlagArg),
    /// `F? n` (g 6): a running program runs the next line only if the flag is set, and
    /// skips it otherwise.
    TestFlag(FlagArg),
    /// `x⇄ r` (f 4): exchange X with a register or a matrix element.
    Exchange(RegArg),
    /// `DSE r` (f 5): decrement the loop counter in a register and skip the next line
    /// when it is at or below its limit.
    ///
    /// The register holds a control number `±nnnnn.xxxyy`: the counter `nnnnn`, the limit
    /// `xxx` and the step `yy`, where a step of 0 means 1. The counter moves down by the
    /// step and the register keeps the digits after the point, with the sign of the new
    /// counter. It is Error 1 if the register holds a matrix descriptor, and Error 3 if
    /// it is not allocated.
    Dse(RegArg),
    /// `ISG r` (f 6): increment the loop counter in a register and skip the next line
    /// when it is above its limit.
    ///
    /// The control number is as for [`Op::Dse`], and the counter moves up by the step.
    Isg(RegArg),
    /// `DIM` (f SIN) with `(i)` (COS), `I` (TAN) or a matrix letter: set the highest data
    /// register, or dimension a matrix.
    ///
    /// See [`DimArg`] for each form.
    Dim(DimArg),
    /// `RCL DIM` (RCL SIN) with `(i)` (COS), `I` (TAN) or a matrix letter: recall the
    /// highest data register number, or the dimensions of a matrix.
    ///
    /// See [`DimArg`] for each form.
    RclDim(DimArg),
    /// `RCL MATRIX A` to `RCL MATRIX E`: recall the matrix descriptor into X.
    RclMatrix(MatrixName),
    /// `STO MATRIX A` to `STO MATRIX E`: store X in a matrix.
    ///
    /// A descriptor in X copies that matrix into this one, redimensioning it, which is
    /// Error 10 if the copy does not fit the pool. A number in X is stored in every
    /// element.
    StoMatrix(MatrixName),
    /// `RESULT A` to `RESULT E` (f EEX, then the letter): designate the result matrix.
    ///
    /// The matrix operations store their results in the result matrix.
    SetResult(MatrixName),
    /// `STO RESULT`: designate the matrix whose descriptor is in X as the result matrix.
    ///
    /// A number in X is Error 11 (Owner's Handbook p. 208).
    StoResult,
    /// `RCL RESULT`: recall the descriptor of the result matrix into X.
    RclResult,
    /// `MATRIX n` (f CHS, then a digit): run a matrix function, see [`MatrixFn`].
    Matrix(MatrixFn),
    /// `GTO CHS nnn`: move the program position to line `nnn` and clear the pending
    /// subroutine returns.
    ///
    /// Not programmable. It is Error 4 if the program has no such line. The line is a
    /// [`LineNumber`], so it is always 000 to 999.
    GtoLine(LineNumber),
    /// `P/R` (g R/S): switch between run and program mode. Not programmable.
    ProgramMode,
    /// `SST`: in program mode, step forward one program line, wrapping to line 000 after
    /// the last.
    ///
    /// In Run mode, it executes the line at the program position, branching as a running
    /// program would, and stops. Not programmable.
    SingleStep,
    /// `BST` (g SST): step back one program line, wrapping from line 000 to the last
    /// line. Not programmable.
    BackStep,
    /// `MEM` (g RCL): show the memory status. Not programmable.
    MemoryStatus,
    /// `CLEAR PRGM` (f R↓): in program mode, delete every program line.
    ///
    /// In run mode, it moves to line 000 and keeps the program. Both clear the pending
    /// subroutine returns. Not programmable.
    ClearProgram,
    /// `USER` (f RCL): toggle USER mode. Not programmable.
    UserMode,
    /// `I` (f TAN): turn complex mode on, then build the complex number (real Y, real X)
    /// in X.
    ///
    /// Imaginary X takes the old real X and real X takes the old real Y. Both stacks
    /// drop, and LASTx does not change. It is Error 1 if X or Y holds a matrix
    /// descriptor, and Error 10 if the pool has no room for the imaginary stack.
    MakeComplex,
    /// `Re⇄Im` (f −): turn complex mode on, then exchange real X and imaginary X.
    ///
    /// It is Error 1 if X holds a matrix descriptor, and Error 10 if the pool has no room
    /// for the imaginary stack.
    SwapReIm,
    /// `(i)` (f COS): show imaginary X until the next key.
    ///
    /// Not programmable. It is Error 3 outside complex mode.
    ShowImaginary,
}

/// How an instruction changes the stack-lift flag once it has executed.
///
/// Stack lift decides what the next number keyed in or recalled does: lift the stack over
/// X, or overwrite X. [`Op::lift_effect`] gives the effect of each instruction. The
/// classification follows Appendix B of the HP-15C Owner's Handbook.
///
/// # Examples
///
/// ```
/// use hp15c_core::{LiftEffect, Op};
///
/// // After ENTER the next number overwrites X, so `3 ENTER 4` keeps 3 in Y.
/// assert_eq!(Op::Enter.lift_effect(), LiftEffect::Disable);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LiftEffect {
    /// The instruction enables stack lift: the next number keyed in or recalled is lifted
    /// over X.
    Enable,
    /// The instruction disables stack lift: the next number keyed in or recalled
    /// overwrites X.
    Disable,
    /// The instruction leaves the flag as it was before it.
    Neutral,
}

impl Op {
    /// Returns how this instruction changes the stack-lift flag, per Appendix B of the
    /// HP-15C Owner's Handbook.
    ///
    /// `ENTER`, `CLx`, `Σ+`, `Σ−` and `←` disable lift. The display-format and angle
    /// settings, `BST`, `SST`, `MEM`, `(i)`, `USER`, `CLEAR PREFIX`, `CLEAR REG`,
    /// `CLEAR Σ`, `PSE`, `R/S`, `P/R` and `GTO CHS nnn` leave it as it was. Every other
    /// instruction enables it, including `DIM`, `MATRIX 0` and `1`, `RESULT` and the
    /// `STO` and `RCL` forms of `MATRIX`, `DIM` and `RESULT`: a recalled descriptor lifts
    /// the stack like a recalled number (p. 175).
    ///
    /// While a number is being keyed in, the digit-entry keys leave the flag unchanged
    /// whatever this returns (Appendix B, footnote); [`Calculator`](crate::Calculator)
    /// applies that rule.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ArithOp, LiftEffect, Op};
    ///
    /// assert_eq!(Op::Arith(ArithOp::Add).lift_effect(), LiftEffect::Enable);
    /// assert_eq!(Op::Enter.lift_effect(), LiftEffect::Disable);
    /// // R/S does not change the flag.
    /// assert_eq!(Op::RunStop.lift_effect(), LiftEffect::Neutral);
    /// ```
    pub fn lift_effect(self) -> LiftEffect {
        match self {
            Op::Enter | Op::ClearX | Op::Backspace => LiftEffect::Disable,
            Op::Stat(StatFn::Add | StatFn::Remove) => LiftEffect::Disable,
            Op::Format(..)
            | Op::SetAngle(_)
            | Op::GtoLine(_)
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

    // CLEAR PREFIX ends the number but leaves stack lift as it was: measured on an
    // original HP-15C, 2026-12-09, where `1 2 f CLEAR PREFIX 3 +` gives 15.
    /// Returns `true` if executing this op ends the number being keyed in.
    ///
    /// Only the keys that edit the number (digits, `.`, `EEX`, `CHS`, `←`) leave it open.
    /// `CLEAR PREFIX` ends it, though it leaves stack lift as it was.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Op};
    ///
    /// assert!(!Op::Digit(Digit::D5).terminates_entry());
    /// assert!(Op::Enter.terminates_entry());
    /// ```
    pub fn terminates_entry(self) -> bool {
        !matches!(
            self,
            Op::Digit(_) | Op::DecimalPoint | Op::Eex | Op::Chs | Op::Backspace
        )
    }
}

/// A register operand of `STO`, `RCL`, `x⇄`, `DSE` and `ISG`.
///
/// It names a storage register directly, through register I, or as an element of a
/// matrix. A register that is not allocated is Error 3 when it is read or written:
/// `DIM (i)` sets how many there are.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, MatrixName, Op, Reg, RegArg};
///
/// // STO 3, STO .3 and STO A name three different places.
/// let r3 = Op::Sto(RegArg::Direct(Reg::numbered(Digit::D3)));
/// let r_dot3 = Op::Sto(RegArg::Direct(Reg::dotted(Digit::D3)));
/// let a = Op::Sto(RegArg::Matrix(MatrixName::A));
/// assert_eq!(r3.to_string(), "STO 3");
/// assert_eq!(r_dot3.to_string(), "STO .3");
/// assert_eq!(a.to_string(), "STO A");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RegArg {
    /// A named register: R0 to R9, R.0 to R.9, or I.
    Direct(Reg),
    /// `(i)` (the COS key): the register that I points to, or a matrix element.
    ///
    /// With a number in I, the register is the data register whose number is the absolute
    /// value of the integer part of I: 0 to 9 are R0 to R9, 10 to 19 are R.0 to R.9, and
    /// 20 to 65 are R20 to R65. R20 to R65 can be reached only this way. It is Error 3 if
    /// that number is above 65.
    ///
    /// When I holds a matrix descriptor, it is the element of that matrix at row R0 and
    /// column R1 instead. It is Error 3 if the matrix has no such element, and Error 1 if
    /// R0 or R1 holds a descriptor.
    Indirect,
    /// A matrix letter A to E: the element of that matrix at row R0 and column R1, used
    /// like a storage register (Owner's Handbook p. 173).
    ///
    /// It is Error 3 if the matrix has no such element, and Error 1 if R0 or R1 holds a
    /// descriptor.
    Matrix(MatrixName),
}

/// The matrix operand of the instructions that take a matrix element by row and column.
///
/// These are [`Op::StoUser`], [`Op::RclUser`], [`Op::StoRowCol`] and [`Op::RclRowCol`].
/// It converts to the equivalent [`RegArg`] with `From`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{ElementArg, MatrixName, RegArg};
///
/// let arg = ElementArg::Matrix(MatrixName::B);
/// assert_eq!(RegArg::from(arg), RegArg::Matrix(MatrixName::B));
/// assert_eq!(RegArg::from(ElementArg::Indirect), RegArg::Indirect);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ElementArg {
    /// A matrix letter A to E.
    Matrix(MatrixName),
    /// `(i)` (the COS key): the matrix whose descriptor is in I.
    ///
    /// With a number in I, it is the data register that number names, as for
    /// [`RegArg::Indirect`].
    Indirect,
}

impl From<Reg> for RegArg {
    /// Wraps a register as the direct register operand [`RegArg::Direct`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Reg, RegArg};
    ///
    /// assert_eq!(RegArg::from(Reg::I), RegArg::Direct(Reg::I));
    /// ```
    fn from(value: Reg) -> RegArg {
        RegArg::Direct(value)
    }
}

impl From<MatrixName> for RegArg {
    /// Wraps a matrix name as the matrix operand [`RegArg::Matrix`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{MatrixName, RegArg};
    ///
    /// assert_eq!(RegArg::from(MatrixName::A), RegArg::Matrix(MatrixName::A));
    /// ```
    fn from(value: MatrixName) -> RegArg {
        RegArg::Matrix(value)
    }
}

impl From<MatrixName> for ElementArg {
    /// Wraps a matrix name as the matrix operand [`ElementArg::Matrix`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ElementArg, MatrixName};
    ///
    /// assert_eq!(ElementArg::from(MatrixName::A), ElementArg::Matrix(MatrixName::A));
    /// ```
    fn from(value: MatrixName) -> ElementArg {
        ElementArg::Matrix(value)
    }
}

impl From<ElementArg> for RegArg {
    /// Converts an element operand to the register operand that names the same place.
    fn from(arg: ElementArg) -> RegArg {
        match arg {
            ElementArg::Matrix(name) => RegArg::Matrix(name),
            ElementArg::Indirect => RegArg::Indirect,
        }
    }
}

/// One of the 25 program labels: 0 to 9, .0 to .9 and A to E.
///
/// A label is stored as its index, which is also the value I holds for `GTO I`: 0 to 9
/// are labels 0 to 9, 10 to 19 are labels .0 to .9, and 20 to 24 are labels A to E. Build
/// one with [`Label::numbered`], [`Label::dotted`], one of the constants [`Label::A`] to
/// [`Label::E`], or [`Label::from_index`]. With the `serde` feature a label is its index,
/// and deserializing fails above 24.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, Label};
///
/// assert_eq!(Label::numbered(Digit::D3).index(), 3);
/// assert_eq!(Label::dotted(Digit::D3).index(), 13);
/// assert_eq!(Label::A.index(), 20);
/// assert_eq!(Label::dotted(Digit::D3).to_string(), ".3");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8"))]
pub struct Label(u8);

/// Number of labels: 0 to 9, .0 to .9 and A to E.
const LABEL_COUNT: u8 = 25;

impl TryFrom<u8> for Label {
    type Error = OutOfRange;

    /// Converts a label index to the label, as [`Label::from_index`] does.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] if `v` is above 24.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Label;
    ///
    /// assert_eq!(Label::try_from(24), Ok(Label::E));
    /// let too_big = Label::try_from(25);
    /// assert_eq!(too_big.unwrap_err().to_string(), "invalid label index 25");
    /// ```
    fn try_from(v: u8) -> Result<Label, OutOfRange> {
        Label::from_index(v).ok_or(OutOfRange::new("label index", u16::from(v)))
    }
}

/// The highest program line, 999.
const MAX_LINE: u16 = 999;

/// A program line number, 000 to 999.
///
/// It is the operand of [`Op::GtoLine`]. The range is checked when a `LineNumber` is
/// made, so code that receives one never checks it again, and a saved state that holds a
/// number above 999 is rejected on load. The saved form is the plain number. A line
/// number does not say that the program has such a line: running [`Op::GtoLine`] to a
/// line past the end of the program is Error 4.
///
/// `Display` shows the three digits the calculator shows: `005`.
///
/// # Examples
///
/// ```
/// use hp15c_core::LineNumber;
///
/// assert_eq!(LineNumber::new(5).map(LineNumber::get), Some(5));
/// assert_eq!(LineNumber::new(5).map(|n| n.to_string()), Some("005".to_string()));
/// assert_eq!(LineNumber::new(1000), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u16", into = "u16"))]
pub struct LineNumber(u16);

impl LineNumber {
    /// Returns line `n`, or `None` if `n` is above 999.
    ///
    /// [`LineNumber::try_from`] gives a `Result` instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::LineNumber;
    ///
    /// assert_eq!(LineNumber::new(999).map(LineNumber::get), Some(999));
    /// assert_eq!(LineNumber::new(1000), None);
    /// ```
    pub const fn new(n: u16) -> Option<LineNumber> {
        if n <= MAX_LINE {
            Some(LineNumber(n))
        } else {
            None
        }
    }

    /// Returns the line number, 0 to 999.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::LineNumber;
    ///
    /// assert_eq!(LineNumber::new(42).map(LineNumber::get), Some(42));
    /// ```
    pub const fn get(self) -> u16 {
        self.0
    }

    /// Returns the three digits of the line number, hundreds first.
    pub(crate) fn digits(self) -> [Digit; 3] {
        let at = |place: u16| {
            let d = u8::try_from(self.0 / place % 10).ok().and_then(Digit::new);
            d.or_invariant(Digit::D0)
        };
        [at(100), at(10), at(1)]
    }
}

impl From<LineNumber> for u16 {
    fn from(n: LineNumber) -> u16 {
        n.0
    }
}

impl TryFrom<u16> for LineNumber {
    type Error = OutOfRange;

    /// Converts `v` to a line number.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] if `v` is above 999. [`LineNumber::new`] gives an `Option`
    /// instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{LineNumber, OutOfRange};
    ///
    /// assert_eq!(LineNumber::try_from(999)?.get(), 999);
    /// let err = LineNumber::try_from(1000).unwrap_err();
    /// assert_eq!(err.to_string(), "invalid program line 1000");
    /// # Ok::<(), OutOfRange>(())
    /// ```
    fn try_from(v: u16) -> Result<LineNumber, OutOfRange> {
        LineNumber::new(v).ok_or(OutOfRange::new("program line", v))
    }
}

impl fmt::Display for LineNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:03}", self.0)
    }
}

impl Label {
    /// Label A, which the √x key types.
    pub const A: Label = Label(20);
    /// Label B, which the eˣ key types.
    pub const B: Label = Label(21);
    /// Label C, which the 10ˣ key types.
    pub const C: Label = Label(22);
    /// Label D, which the yˣ key types.
    pub const D: Label = Label(23);
    /// Label E, which the 1/x key types.
    pub const E: Label = Label(24);

    /// Returns label `n`, from 0 to 9.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label};
    ///
    /// assert_eq!(Label::numbered(Digit::D7).to_string(), "7");
    /// ```
    pub const fn numbered(n: Digit) -> Label {
        Label(n.get())
    }

    /// Returns label `.n`, from .0 to .9.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label};
    ///
    /// assert_eq!(Label::dotted(Digit::D7).to_string(), ".7");
    /// ```
    pub const fn dotted(n: Digit) -> Label {
        Label(n.get() + 10)
    }

    /// Returns the label with index `n`, or `None` if `n` is above 24.
    ///
    /// The index is the one [`Label::index`] returns, and the one in register I for
    /// `GTO I`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Label;
    ///
    /// assert_eq!(Label::from_index(20), Some(Label::A));
    /// assert_eq!(Label::from_index(25), None);
    /// ```
    pub fn from_index(n: u8) -> Option<Label> {
        (n < LABEL_COUNT).then_some(Label(n))
    }

    /// Returns the index of the label, from 0 to 24.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Label;
    ///
    /// assert_eq!(Label::E.index(), 24);
    /// ```
    pub fn index(self) -> u8 {
        self.0
    }

    /// Returns `true` if this is one of the labels .0 to .9.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label};
    ///
    /// assert!(Label::dotted(Digit::D0).is_dotted());
    /// assert!(!Label::numbered(Digit::D0).is_dotted());
    /// ```
    pub fn is_dotted(self) -> bool {
        (10..20).contains(&self.0)
    }
}

impl From<MatrixName> for Label {
    /// Converts a matrix name to the label with the same letter: A for matrix A, up to E
    /// for matrix E.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Label, MatrixName};
    ///
    /// assert_eq!(Label::from(MatrixName::C), Label::C);
    /// ```
    fn from(name: MatrixName) -> Label {
        [Label::A, Label::B, Label::C, Label::D, Label::E]
            .get(name.index())
            .copied()
            .or_invariant(Label::A)
    }
}

impl From<Label> for Target {
    /// Wraps a label as the target [`Target::Label`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Label, Target};
    ///
    /// assert_eq!(Target::from(Label::A), Target::Label(Label::A));
    /// ```
    fn from(value: Label) -> Target {
        Target::Label(value)
    }
}

impl From<Digit> for FlagArg {
    /// Wraps a digit as the flag number [`FlagArg::Number`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, FlagArg};
    ///
    /// assert_eq!(FlagArg::from(Digit::D3), FlagArg::Number(Digit::D3));
    /// ```
    fn from(value: Digit) -> FlagArg {
        FlagArg::Number(value)
    }
}

impl From<Digit> for FormatArg {
    /// Wraps a digit as the digit count [`FormatArg::Number`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, FormatArg};
    ///
    /// assert_eq!(FormatArg::from(Digit::D4), FormatArg::Number(Digit::D4));
    /// ```
    fn from(value: Digit) -> FormatArg {
        FormatArg::Number(value)
    }
}

impl From<MatrixName> for DimArg {
    /// Wraps a matrix name as the matrix operand [`DimArg::Matrix`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{DimArg, MatrixName};
    ///
    /// assert_eq!(DimArg::from(MatrixName::C), DimArg::Matrix(MatrixName::C));
    /// ```
    fn from(value: MatrixName) -> DimArg {
        DimArg::Matrix(value)
    }
}

/// The place that `GTO` and `GSB` go to: a label, or the one that register I names.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Label, Op, Target};
///
/// let gto_a = Op::Gto(Target::Label(Label::A));
/// assert_eq!(gto_a.to_string(), "GTO A");
/// assert_eq!(Op::Gsb(Target::Indirect).to_string(), "GSB I");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Target {
    /// A named label.
    Label(Label),
    /// `I` (the TAN key): the label or line that register I names.
    ///
    /// If I holds a matrix descriptor, the target is the label with the matrix's letter,
    /// A to E, and nothing else about the matrix counts (Owner's Handbook p. 174).
    ///
    /// If I holds a number, the target depends on its sign. A number that is not negative
    /// gives the label whose index is the integer part of I (see [`Label`]), and it is
    /// Error 4 above 24. A negative number gives a line instead: the program position
    /// goes to the line numbered by the integer part of |I|, which is Error 4 if the
    /// program has fewer lines than that.
    ///
    /// It is also Error 4 if the label is not in the program.
    Indirect,
}

/// The flag operand of `SF`, `CF` and `F?`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, FlagArg, Op};
///
/// assert_eq!(Op::SetFlag(FlagArg::Number(Digit::D3)).to_string(), "SF 3");
/// assert_eq!(Op::TestFlag(FlagArg::Indirect).to_string(), "F? I");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FlagArg {
    /// Flag 0 to 9.
    Number(Digit),
    /// `I` (the TAN key): the flag whose number is in register I.
    ///
    /// The number is the integer part of |I|. It is Error 6 if it is above 9, and Error 1
    /// if I holds a matrix descriptor.
    Indirect,
}

/// The 12 conditional tests: each compares X with 0 or with Y.
///
/// A program runs the line after a test only if it holds. Use [`Test::holds`] to evaluate
/// one on two numbers.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Op, Test};
///
/// assert_eq!(Op::Test(Test::XLeY).to_string(), "x≤y");
/// assert_eq!(Op::Test(Test::XGtZero).to_string(), "TEST 1");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Test {
    /// `x≤y` (g ÷): X is less than or equal to Y.
    XLeY,
    /// `x=0` (g ×): X is zero.
    XEqZero,
    /// `x≠0` (TEST 0): X is not zero.
    XNeZero,
    /// `x>0` (TEST 1): X is greater than zero.
    XGtZero,
    /// `x<0` (TEST 2): X is less than zero.
    XLtZero,
    /// `x≥0` (TEST 3): X is greater than or equal to zero.
    XGeZero,
    /// `x≤0` (TEST 4): X is less than or equal to zero.
    XLeZero,
    /// `x=y` (TEST 5): X equals Y.
    XEqY,
    /// `x≠y` (TEST 6): X does not equal Y.
    XNeY,
    /// `x>y` (TEST 7): X is greater than Y.
    XGtY,
    /// `x<y` (TEST 8): X is less than Y.
    XLtY,
    /// `x≥y` (TEST 9): X is greater than or equal to Y.
    XGeY,
}

impl Test {
    /// All 12 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Test;
    ///
    /// assert_eq!(Test::ALL.len(), 12);
    /// assert_eq!(Test::ALL[0], Test::XLeY);
    /// assert_eq!(Test::ALL.last(), Some(&Test::XGeY));
    /// ```
    pub const ALL: [Test; 12] = [
        Test::XLeY,
        Test::XEqZero,
        Test::XNeZero,
        Test::XGtZero,
        Test::XLtZero,
        Test::XGeZero,
        Test::XLeZero,
        Test::XEqY,
        Test::XNeY,
        Test::XGtY,
        Test::XLtY,
        Test::XGeY,
    ];
}

impl Test {
    /// Each test selected by a digit after `g TEST`. `x≤y` and `x=0` have their own keys.
    const DIGITS: [(Test, Digit); 10] = [
        (Test::XNeZero, Digit::D0),
        (Test::XGtZero, Digit::D1),
        (Test::XLtZero, Digit::D2),
        (Test::XGeZero, Digit::D3),
        (Test::XLeZero, Digit::D4),
        (Test::XEqY, Digit::D5),
        (Test::XNeY, Digit::D6),
        (Test::XGtY, Digit::D7),
        (Test::XLtY, Digit::D8),
        (Test::XGeY, Digit::D9),
    ];

    /// Returns the test selected by the digit after `g TEST`.
    pub(crate) fn from_digit(d: Digit) -> Test {
        Test::DIGITS
            .iter()
            .find_map(|&(t, digit)| (digit == d).then_some(t))
            .or_invariant(Test::XGeY)
    }

    /// Returns the digit after `g TEST` that selects the test, or `None` for `x≤y` and
    /// `x=0`.
    pub(crate) fn digit(self) -> Option<Digit> {
        Test::DIGITS
            .iter()
            .find_map(|&(t, digit)| (t == self).then_some(digit))
    }

    /// Returns `true` if the test reads Y: the six that compare X with Y, and not the
    /// tests against zero.
    pub(crate) fn compares_y(self) -> bool {
        matches!(
            self,
            Test::XLeY | Test::XEqY | Test::XNeY | Test::XGtY | Test::XLtY | Test::XGeY
        )
    }

    /// Returns `true` if the test holds for the numbers `x` and `y`, which stand for X
    /// and Y.
    ///
    /// The tests against zero ignore `y`. This compares two real numbers; the calculator
    /// also applies the rules for complex numbers (Owner's Handbook p. 132) and for
    /// matrix descriptors (p. 174).
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Real, Test};
    ///
    /// let two = Real::from(2_u8);
    /// let three = Real::from(3_u8);
    /// assert!(Test::XLtY.holds(two, three));
    /// assert!(!Test::XGeY.holds(two, three));
    /// // The tests against zero ignore `y`.
    /// assert!(Test::XEqZero.holds(Real::ZERO, three));
    /// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, FormatArg, FormatKind, Op};
///
/// let sci_4 = Op::Format(FormatKind::Sci, FormatArg::Number(Digit::D4));
/// assert_eq!(sci_4.to_string(), "SCI 4");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FormatKind {
    /// `FIX` (f 7): fixed-point notation, with a fixed number of digits after the decimal
    /// point.
    Fix,
    /// `SCI` (f 8): scientific notation, a mantissa and a power of ten.
    Sci,
    /// `ENG` (f 9): engineering notation, with an exponent that is a multiple of three.
    Eng,
}

impl FormatKind {
    /// All 3 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::FormatKind;
    ///
    /// assert_eq!(FormatKind::ALL.len(), 3);
    /// assert_eq!(FormatKind::ALL[0], FormatKind::Fix);
    /// assert_eq!(FormatKind::ALL.last(), Some(&FormatKind::Eng));
    /// ```
    pub const ALL: [FormatKind; 3] = [FormatKind::Fix, FormatKind::Sci, FormatKind::Eng];
}

impl FormatKind {
    /// Each notation with the digit key that selects it after `f`.
    const KEYS: [(FormatKind, Key); 3] = [
        (FormatKind::Fix, Key::D7),
        (FormatKind::Sci, Key::D8),
        (FormatKind::Eng, Key::D9),
    ];

    /// Returns the notation that a digit key selects after `f`, or `None` for any other
    /// key.
    pub(crate) fn from_key(key: Key) -> Option<FormatKind> {
        FormatKind::KEYS
            .iter()
            .find_map(|&(kind, k)| (k == key).then_some(kind))
    }

    /// Returns the digit key that selects the notation after `f`: 7, 8 or 9.
    pub(crate) fn key(self) -> Key {
        FormatKind::KEYS
            .iter()
            .find_map(|&(kind, k)| (kind == self).then_some(k))
            .or_invariant(Key::D7)
    }
}

/// The digit-count operand of `FIX`, `SCI` and `ENG`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, FormatArg, FormatKind, Op};
///
/// let fix_i = Op::Format(FormatKind::Fix, FormatArg::Indirect);
/// assert_eq!(fix_i.to_string(), "FIX I");
/// assert_eq!(FormatArg::Number(Digit::D2).to_string(), "2");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FormatArg {
    /// A digit count from 0 to 9.
    Number(Digit),
    /// `I` (the TAN key): the digit count is taken from register I.
    ///
    /// See [`Op::Format`] for how the count is read from I.
    Indirect,
}

/// The operand of `DIM` and `RCL DIM`: the data registers or a matrix.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, MatrixName, StackRegister, Value};
///
/// let mut calc = Calculator::new();
/// // 3 ENTER 4 f DIM A: matrix A is 3 × 4 (rows from Y, columns from X).
/// calc.press_keys("3 ENTER 4 f SIN sqrt")?;
/// let a = calc.matrix(MatrixName::A);
/// assert_eq!((a.rows(), a.cols()), (3, 4));
/// // RCL DIM A recalls the rows into Y and the columns into X.
/// calc.press_keys("RCL SIN sqrt")?;
/// assert_eq!(calc.stack(StackRegister::X), Value::Number(4_u8.into()));
/// assert_eq!(calc.stack(StackRegister::Y), Value::Number(3_u8.into()));
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DimArg {
    /// `(i)` (the COS key): the highest data register.
    ///
    /// `DIM (i)` sets the highest data register to the integer part of X. A value below 1
    /// gives R1, and a value above 65 is Error 10, as is a value for which the pool has
    /// no room. It is Error 1 if X holds a matrix descriptor. The stack is unchanged.
    /// `RCL DIM (i)` recalls the highest data register number, `dd`, into X.
    Registers,
    /// `I` (the TAN key): the matrix whose descriptor is in register I.
    ///
    /// Works like `DIM A` to `DIM E` and `RCL DIM A` to `RCL DIM E` on that matrix. It is
    /// Error 11 if I holds a number (Owner's Handbook pp. 174 and 208).
    Indirect,
    /// Matrix `A` to `E`.
    ///
    /// `DIM` dimensions the matrix to |int Y| rows and |int X| columns. Either count 0
    /// gives 0 × 0. It is Error 10 if the pool has no room for the elements, and Error 1
    /// if X or Y holds a matrix descriptor. The stack is unchanged. `RCL DIM` recalls the
    /// rows of the matrix into Y and its columns into X.
    Matrix(MatrixName),
}

impl Op {
    /// Returns `true` if the instruction can be stored as a program line.
    ///
    /// `←`, `CLEAR PREFIX`, `GTO CHS nnn`, `P/R`, `SST`, `BST`, `MEM`, `CLEAR PRGM`,
    /// `USER` and `(i)` cannot.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Op;
    ///
    /// assert!(Op::Rtn.is_programmable());
    /// assert!(!Op::ProgramMode.is_programmable());
    /// ```
    pub fn is_programmable(self) -> bool {
        !matches!(
            self,
            Op::Backspace
                | Op::ClearPrefix
                | Op::GtoLine(_)
                | Op::ProgramMode
                | Op::SingleStep
                | Op::BackStep
                | Op::MemoryStatus
                | Op::ClearProgram
                | Op::UserMode
                | Op::ShowImaginary
        )
    }

    /// Returns `true` if this is the "User" form of `STO` or `RCL`, which a program lists
    /// with `u` in place of the dash after the line number.
    ///
    /// The forms are [`Op::StoUser`] and [`Op::RclUser`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ElementArg, MatrixName, Op};
    ///
    /// assert!(Op::StoUser(ElementArg::Matrix(MatrixName::A)).is_user_form());
    /// assert!(!Op::StoRowCol(ElementArg::Matrix(MatrixName::A)).is_user_form());
    /// ```
    pub fn is_user_form(self) -> bool {
        matches!(self, Op::StoUser(_) | Op::RclUser(_))
    }

    // `GSB .n` takes two bytes although p. 218 of the Owner's Handbook does not list it:
    // measured on an original HP-15C, 2026-12-12, check 45 in `docs/checks-round3.md`.
    /// Returns the program memory the instruction takes, in bytes: 1 or 2, or 0 if it is
    /// not programmable.
    ///
    /// Two bytes: `LBL .n`, `GTO .n` and `GSB .n`; `SF`, `CF` and `F?`; `FIX`, `SCI` and
    /// `ENG` in all forms; `x⇄`, `DSE` and `ISG` on R2 to R.9; `STO` and `RCL` with an
    /// arithmetic operator; `MATRIX n`; `STO MATRIX A` to `E`; `SOLVE` and `∫` with every
    /// label; the "User" forms of `STO` and `RCL` ([`Op::StoUser`], [`Op::RclUser`]); and
    /// `STO g (i)` and `RCL g (i)`. Everything else takes one byte, including `DIM A` to
    /// `E` and `DIM I`, `RCL MATRIX`, the `RESULT` forms and `STO g A` to `E`. Owner's
    /// Handbook p. 218 lists the two-byte instructions, but not `GSB .n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Label, Op};
    ///
    /// assert_eq!(Op::Enter.bytes(), 1);
    /// assert_eq!(Op::Label(Label::dotted(Digit::D1)).bytes(), 2);
    /// assert_eq!(Op::ProgramMode.bytes(), 0);
    /// ```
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
    use crate::test_util::assert_all_is_every_variant;

    fn line(n: u16) -> LineNumber {
        LineNumber::new(n).unwrap()
    }

    #[test]
    fn line_number_accepts_0_to_999_only() {
        for n in 0..=999 {
            assert_eq!(LineNumber::new(n).map(LineNumber::get), Some(n));
        }
        assert_eq!(LineNumber::new(1000), None);
        assert_eq!(LineNumber::new(u16::MAX), None);
        assert_eq!(
            LineNumber::try_from(1000).unwrap_err().to_string(),
            "invalid program line 1000"
        );
        assert_eq!(line(5).to_string(), "005");
        assert_eq!(line(5).digits(), [Digit::D0, Digit::D0, Digit::D5]);
        assert_eq!(line(907).digits(), [Digit::D9, Digit::D0, Digit::D7]);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn line_number_saved_as_a_plain_number() {
        assert_eq!(serde_json::to_string(&line(5)).unwrap(), "5");
        assert_eq!(
            serde_json::to_string(&Op::GtoLine(line(5))).unwrap(),
            "{\"GtoLine\":5}"
        );
        assert_eq!(
            serde_json::from_str::<LineNumber>("999").unwrap(),
            line(999)
        );
        assert!(serde_json::from_str::<LineNumber>("1000").is_err());
        assert!(serde_json::from_str::<LineNumber>("60000").is_err());
    }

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
            (Op::Sto(RegArg::Matrix(MatrixName::C)), "44 13"),
            (Op::Rcl(dotted(3)), "45 .3"),
            (Op::Rcl(ind), "45 25"),
            (Op::Rcl(RegArg::Indirect), "45 24"),
            (Op::Rcl(RegArg::Matrix(MatrixName::E)), "45 15"),
            (Op::StoArith(Sub, ind), "44,30,25"),
            (Op::StoArith(Mul, RegArg::Indirect), "44,20,24"),
            (Op::StoArith(Add, RegArg::Matrix(MatrixName::A)), "44,40,11"),
            (Op::RclArith(Add, dotted(0)), "45,40,.0"),
            (Op::StoUser(ElementArg::Matrix(MatrixName::A)), "44 11"),
            (Op::StoUser(ElementArg::Indirect), "44 24"),
            (Op::RclUser(ElementArg::Matrix(MatrixName::B)), "45 12"),
            (Op::RclUser(ElementArg::Indirect), "45 24"),
            (Op::StoRowCol(ElementArg::Matrix(MatrixName::A)), "44,43,11"),
            (Op::StoRowCol(ElementArg::Indirect), "44,43,24"),
            (Op::RclRowCol(ElementArg::Matrix(MatrixName::E)), "45,43,15"),
            (Op::RclRowCol(ElementArg::Indirect), "45,43,24"),
            (Op::Exchange(dotted(2)), "42, 4,.2"),
            (Op::Exchange(RegArg::Matrix(MatrixName::A)), "42, 4,11"),
            (Op::Dse(RegArg::Matrix(MatrixName::B)), "42, 5,12"),
            (Op::Isg(dotted(5)), "42, 6,.5"),
            (Op::Isg(reg(9)), "42, 6, 9"),
            (Op::Dim(DimArg::Indirect), "42,23,25"),
            (Op::Dim(DimArg::Matrix(MatrixName::B)), "42,23,12"),
            (Op::RclDim(DimArg::Indirect), "45,23,25"),
            (Op::RclDim(DimArg::Matrix(MatrixName::E)), "45,23,15"),
            (Op::SetFlag(FlagArg::Number(Digit::D9)), "43, 4, 9"),
            (Op::SetFlag(FlagArg::Indirect), "43, 4,25"),
            (Op::ClearFlag(FlagArg::Indirect), "43, 5,25"),
            (Op::Gto(Target::Label(label(3))), "22  3"),
            (Op::Gsb(Target::Label(label(20))), "32 11"),
            (Op::Gsb(Target::Label(label(11))), "32 .1"),
            (Op::Test(Test::XGtZero), "43,30, 1"),
            (Op::Test(Test::XLtZero), "43,30, 2"),
            (Op::Test(Test::XGeZero), "43,30, 3"),
            (Op::Test(Test::XLeZero), "43,30, 4"),
            (Op::Test(Test::XEqY), "43,30, 5"),
            (Op::Test(Test::XNeY), "43,30, 6"),
            (Op::Test(Test::XGtY), "43,30, 7"),
            (Op::Test(Test::XLtY), "43,30, 8"),
            (Op::Matrix(MatrixFn::PartitionedToTilde), "42,16, 2"),
            (Op::Matrix(MatrixFn::TildeToPartitioned), "42,16, 3"),
            (Op::Matrix(MatrixFn::Transpose), "42,16, 4"),
            (Op::Matrix(MatrixFn::TransposeMultiply), "42,16, 5"),
            (Op::Matrix(MatrixFn::Residual), "42,16, 6"),
            (Op::Matrix(MatrixFn::RowNorm), "42,16, 7"),
            (Op::Matrix(MatrixFn::FrobeniusNorm), "42,16, 8"),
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
            Op::GtoLine(line(5)),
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
    fn monadic_all_lists_every_variant_once() {
        assert_all_is_every_variant!(
            MonadicFn:
            Sqrt, Square, Exp, Ln, Exp10, Log10, Reciprocal, Abs, Int, Frac, Round, Sin,
            Cos, Tan, Asin, Acos, Atan, Sinh, Cosh, Tanh, Asinh, Acosh, Atanh, Factorial,
            ToHms, ToHours, ToRad, ToDeg,
        );
    }

    #[test]
    fn dyadic_all_lists_every_variant_once() {
        assert_all_is_every_variant!(DyadicFn: Power, Permutations, Combinations);
    }

    #[test]
    fn stat_all_lists_every_variant_once() {
        assert_all_is_every_variant!(
            StatFn:
            Add, Remove, Clear, Mean, StdDev, LinearRegression, Estimate, Recall,
        );
    }

    #[test]
    fn test_all_lists_every_variant_once() {
        assert_all_is_every_variant!(
            Test:
            XLeY, XEqZero, XNeZero, XGtZero, XLtZero, XGeZero, XLeZero, XEqY, XNeY, XGtY,
            XLtY, XGeY,
        );
    }

    #[test]
    fn matrix_fn_all_lists_every_variant_once() {
        assert_all_is_every_variant!(
            MatrixFn:
            ClearAll, ResetIndices, PartitionedToTilde, TildeToPartitioned, Transpose,
            TransposeMultiply, Residual, RowNorm, FrobeniusNorm, Determinant,
        );
    }

    #[test]
    fn angle_mode_all_lists_every_variant_once() {
        assert_all_is_every_variant!(AngleMode: Deg, Rad, Grad);
    }

    #[test]
    fn format_kind_all_lists_every_variant_once() {
        assert_all_is_every_variant!(FormatKind: Fix, Sci, Eng);
    }

    #[test]
    fn matrix_function_digits() {
        let mut seen = Vec::new();
        for d in Digit::ALL {
            let f = MatrixFn::from_digit(d);
            assert_eq!(f.digit(), d);
            assert!(!seen.contains(&f), "{f:?} has two digits");
            seen.push(f);
        }
    }

    #[test]
    fn test_digits_are_a_bijection() {
        let mut with_digit = 0;
        for t in Test::ALL {
            if let Some(d) = t.digit() {
                assert_eq!(Test::from_digit(d), t);
                with_digit += 1;
            }
        }
        assert_eq!(with_digit, 10);
        assert_eq!(Test::XLeY.digit(), None);
        assert_eq!(Test::XEqZero.digit(), None);
        for d in Digit::ALL {
            assert_eq!(Test::from_digit(d).digit(), Some(d));
        }
    }

    #[test]
    fn arithmetic_keys_are_a_bijection() {
        let ops = [ArithOp::Add, ArithOp::Sub, ArithOp::Mul, ArithOp::Div];
        for op in ops {
            assert_eq!(ArithOp::from_key(op.key()), Some(op));
        }
        let typed: Vec<ArithOp> = Key::ALL.into_iter().filter_map(ArithOp::from_key).collect();
        assert_eq!(typed.len(), ops.len());
        for key in Key::ALL {
            if let Some(op) = ArithOp::from_key(key) {
                assert_eq!(op.key(), key);
            }
        }
    }

    #[test]
    fn format_keys_are_a_bijection() {
        for kind in FormatKind::ALL {
            assert_eq!(FormatKind::from_key(kind.key()), Some(kind));
        }
        let typed: Vec<FormatKind> = Key::ALL
            .into_iter()
            .filter_map(FormatKind::from_key)
            .collect();
        assert_eq!(typed.len(), FormatKind::ALL.len());
        for key in Key::ALL {
            if let Some(kind) = FormatKind::from_key(key) {
                assert_eq!(kind.key(), key);
            }
        }
    }

    #[test]
    fn a_matrix_name_is_the_label_with_the_same_letter() {
        for name in MatrixName::ALL {
            assert_eq!(usize::from(Label::from(name).index()), 20 + name.index());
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
        let r = |n: u64| Real::from_scaled(n, 0);
        let neg = -Real::from_scaled(2, 0);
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
            Op::GtoLine(line(5)),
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
