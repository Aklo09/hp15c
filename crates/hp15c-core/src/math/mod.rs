//! The calculator's mathematical functions, independent of any calculator state.
//!
//! Each function takes plain [`Real`] arguments (and an [`AngleMode`] or [`Notation`]
//! where the result depends on one) and returns the result with an overflow flag, so
//! other code can reuse them without a [`Calculator`](crate::Calculator). The complex
//! versions are in [`complex`], and the matrix arithmetic in [`linalg`].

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
use crate::op::{AngleMode, DyadicFn, MonadicFn};

/// Applies a one-number function to `x`.
///
/// `angle` is used by the trigonometric functions and their inverses, and `notation` by
/// RND.
///
/// # Errors
///
/// Returns the error of the function, usually [`Error::ImproperMath`]; see the
/// functions in [`sci`], [`conv`] and [`prob`].
pub fn monadic(
    f: MonadicFn,
    x: Real,
    angle: AngleMode,
    notation: Notation,
) -> Result<Arith, Error> {
    let exact = |value| Arith {
        value,
        overflow: false,
    };
    match f {
        MonadicFn::Sqrt => sci::sqrt(x),
        MonadicFn::Square => Ok(sci::square(x)),
        MonadicFn::Exp => sci::exp(x),
        MonadicFn::Ln => sci::ln(x),
        MonadicFn::Exp10 => sci::exp10(x),
        MonadicFn::Log10 => sci::log10(x),
        MonadicFn::Reciprocal => sci::reciprocal(x),
        MonadicFn::Abs => Ok(exact(x.abs())),
        MonadicFn::Int => Ok(exact(x.trunc())),
        MonadicFn::Frac => Ok(exact(x.fract())),
        MonadicFn::Round => Ok(exact(round_to_notation(x, notation))),
        MonadicFn::Sin => sci::sin(x, angle),
        MonadicFn::Cos => sci::cos(x, angle),
        MonadicFn::Tan => sci::tan(x, angle),
        MonadicFn::Asin => sci::asin(x, angle),
        MonadicFn::Acos => sci::acos(x, angle),
        MonadicFn::Atan => sci::atan(x, angle),
        MonadicFn::Sinh => sci::sinh(x),
        MonadicFn::Cosh => sci::cosh(x),
        MonadicFn::Tanh => sci::tanh(x),
        MonadicFn::Asinh => sci::asinh(x),
        MonadicFn::Acosh => sci::acosh(x),
        MonadicFn::Atanh => sci::atanh(x),
        MonadicFn::Factorial => prob::factorial(x),
        MonadicFn::ToHms => Ok(conv::to_hms(x)),
        MonadicFn::ToHours => Ok(conv::to_hours(x)),
        MonadicFn::ToRad => conv::to_radians(x),
        MonadicFn::ToDeg => conv::to_degrees(x),
    }
}

/// Applies a two-number function to `y` and `x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] when the arguments are outside the function's
/// domain; see [`sci::power`], [`prob::permutations`] and [`prob::combinations`].
pub fn dyadic(f: DyadicFn, y: Real, x: Real) -> Result<Arith, Error> {
    match f {
        DyadicFn::Power => sci::power(y, x),
        DyadicFn::Permutations => prob::permutations(y, x),
        DyadicFn::Combinations => prob::combinations(y, x),
    }
}
