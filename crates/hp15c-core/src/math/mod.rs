//! The calculator's mathematical functions, independent of any calculator state.
//!
//! Use them to compute with the HP-15C's 10-digit arithmetic without a
//! [`Calculator`](crate::Calculator). Most functions take plain [`Real`] arguments (and
//! an [`AngleMode`] or [`Notation`] where the result depends on one) and return the
//! result with an overflow flag, so other code can reuse them freely. The exceptions are
//! the functions of [`complex`], which take [`Complex`](complex::Complex) values, those
//! of [`linalg`], which take slices of numbers and some of which return a `Vec<Real>` or
//! a [`Real`] with no flag, and [`sci::pi`], which returns a [`Real`].
//!
//! The functions are grouped by topic:
//!
//! - [`sci`]: powers, logarithms, trigonometric and hyperbolic functions, and
//!   percentages.
//! - [`complex`]: the same functions and the four operations for complex numbers.
//! - [`conv`]: rectangular and polar coordinates, hours and `H.MMSSss`, degrees and
//!   radians.
//! - [`prob`]: factorial, permutations and combinations.
//! - [`linalg`]: matrix arithmetic that matches the calculator digit for digit.
//!
//! To pick a function by an operation code at run time, use [`monadic`] for one-number
//! functions, [`dyadic`] for two-number functions and [`arith`] for the four operations.
//! Otherwise call the function in its module directly.
//!
//! # Examples
//!
//! ```
//! use hp15c_core::math::monadic;
//! use hp15c_core::{AngleMode, MonadicFn, Notation, Real};
//!
//! // The sine of 30 degrees is exactly one half.
//! let sin = monadic(MonadicFn::Sin, Real::from(30_u8), AngleMode::Deg, Notation::default())?;
//! assert_eq!(sin.value, "0.5".parse()?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod angle;
pub mod complex;
pub mod conv;
pub(crate) mod integrate;
pub mod linalg;
pub mod prob;
pub mod sci;
pub(crate) mod solve;
pub(crate) mod stats;
mod wide;

use crate::display::{Notation, round_to_notation};
use crate::error::Error;
use crate::number::{Arith, Real};
use crate::op::{AngleMode, ArithOp, DyadicFn, MonadicFn};

/// Returns the result of the one-number function `f` on `x`.
///
/// `angle` is used by the trigonometric functions and their inverses, and `notation` by
/// [`MonadicFn::Round`], which rounds `x` to what `notation` shows. FIX `n` rounds to the
/// decimals it shows, at most `n`, and a number that FIX shows in scientific form is
/// rounded like SCI `n`. SCI `n` and ENG `n` round to `n + 1` significant digits, even
/// where the display has room for only 7. The other functions ignore both.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] when `x` is outside the domain of `f`: a negative `x`
/// for `Sqrt`, zero for `Reciprocal`, zero or a negative `x` for `Ln` and `Log10`,
/// `|x| > 1` for `Asin` and `Acos`, `x < 1` for `Acosh`, `|x| ≥ 1` for `Atanh`, and a
/// negative integer for `Factorial`. The other functions never fail. See the functions of
/// [`sci`], [`conv`] and [`prob`].
///
/// # Examples
///
/// ```
/// use hp15c_core::math::monadic;
/// use hp15c_core::{AngleMode, Digit, Error, MonadicFn, Notation, Real};
///
/// let (deg, fix2) = (AngleMode::Deg, Notation::fix(Digit::D2));
/// // RND rounds to what FIX 2 displays.
/// let x: Real = "12345.6789".parse()?;
/// assert_eq!(monadic(MonadicFn::Round, x, deg, fix2)?.value, "12345.68".parse()?);
/// // The error is the one of the function.
/// assert_eq!(monadic(MonadicFn::Sqrt, -x, deg, fix2), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn monadic(
    f: MonadicFn,
    x: Real,
    angle: AngleMode,
    notation: Notation,
) -> Result<Arith, Error> {
    match f {
        MonadicFn::Sqrt => sci::sqrt(x),
        MonadicFn::Square => Ok(sci::square(x)),
        MonadicFn::Exp => Ok(sci::exp(x)),
        MonadicFn::Ln => sci::ln(x),
        MonadicFn::Exp10 => Ok(sci::exp10(x)),
        MonadicFn::Log10 => sci::log10(x),
        MonadicFn::Reciprocal => sci::reciprocal(x),
        MonadicFn::Abs => Ok(Arith::exact(x.abs())),
        MonadicFn::Int => Ok(Arith::exact(x.trunc())),
        MonadicFn::Frac => Ok(Arith::exact(x.fract())),
        MonadicFn::Round => Ok(Arith::exact(round_to_notation(x, notation))),
        MonadicFn::Sin => Ok(sci::sin(x, angle)),
        MonadicFn::Cos => Ok(sci::cos(x, angle)),
        MonadicFn::Tan => Ok(sci::tan(x, angle)),
        MonadicFn::Asin => sci::asin(x, angle),
        MonadicFn::Acos => sci::acos(x, angle),
        MonadicFn::Atan => Ok(sci::atan(x, angle)),
        MonadicFn::Sinh => Ok(sci::sinh(x)),
        MonadicFn::Cosh => Ok(sci::cosh(x)),
        MonadicFn::Tanh => Ok(sci::tanh(x)),
        MonadicFn::Asinh => Ok(sci::asinh(x)),
        MonadicFn::Acosh => sci::acosh(x),
        MonadicFn::Atanh => sci::atanh(x),
        MonadicFn::Factorial => prob::factorial(x),
        MonadicFn::ToHms => Ok(conv::to_hms(x)),
        MonadicFn::ToHours => Ok(conv::to_hours(x)),
        MonadicFn::ToRad => Ok(conv::to_radians(x)),
        MonadicFn::ToDeg => Ok(conv::to_degrees(x)),
    }
}

/// Returns the result of the two-number function `f` on `y` and `x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] when the arguments are outside the function's domain;
/// see [`sci::power`], [`prob::permutations`] and [`prob::combinations`].
///
/// # Examples
///
/// ```
/// use hp15c_core::math::dyadic;
/// use hp15c_core::{DyadicFn, Real};
///
/// // 52 cards taken 5 at a time, without regard to order.
/// let hands = dyadic(DyadicFn::Combinations, Real::from(52_u8), Real::from(5_u8))?;
/// assert_eq!(hands.value, Real::from(2_598_960_u32));
/// # Ok::<(), hp15c_core::Error>(())
/// ```
pub fn dyadic(f: DyadicFn, y: Real, x: Real) -> Result<Arith, Error> {
    match f {
        DyadicFn::Power => sci::power(y, x),
        DyadicFn::Permutations => prob::permutations(y, x),
        DyadicFn::Combinations => prob::combinations(y, x),
    }
}

/// Returns `y + x`, `y − x`, `y × x` or `y ÷ x`, as `op` says.
///
/// This is the arithmetic of the `+ − × ÷` keys on two numbers. For complex numbers use
/// [`complex::arith`].
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] for a division by zero.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::arith;
/// use hp15c_core::{ArithOp, Error, Real};
///
/// let (y, x) = (Real::from(7_u8), Real::from(2_u8));
/// assert_eq!(arith(ArithOp::Div, y, x)?.value, "3.5".parse()?);
/// // A sum above the range clamps and sets the overflow flag.
/// assert!(arith(ArithOp::Add, Real::MAX, Real::MAX)?.overflow);
/// assert_eq!(arith(ArithOp::Div, y, Real::ZERO), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn arith(op: ArithOp, y: Real, x: Real) -> Result<Arith, Error> {
    match op {
        ArithOp::Add => Ok(y.plus(x)),
        ArithOp::Sub => Ok(y.minus(x)),
        ArithOp::Mul => Ok(y.times(x)),
        ArithOp::Div => y.divided_by(x),
    }
}
