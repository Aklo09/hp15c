//! Powers, logarithms, trigonometric and hyperbolic functions, and percentages.
//!
//! Use these to compute with the calculator's rounding and range without a
//! [`Calculator`](crate::Calculator). Each function takes [`Real`] values, and an
//! [`AngleMode`] where an angle is involved. It returns an [`Arith`] with the overflow
//! flag. A function that is undefined for some arguments, such as [`sqrt`], [`ln`] or
//! [`power`], returns a `Result` instead, with an [`Error`] for the arguments outside its
//! domain. [`power`] and [`sin`] are good places to start.
//!
//! # Accuracy
//!
//! [`square`], [`sqrt`], [`reciprocal`] and [`percent`] work on exact values and round
//! once, like the arithmetic of [`Real`]. [`percent_change`] rounds the difference and
//! then the quotient. The other functions compute in `f64`, which holds about 15 digits,
//! and round the result to 10. A result is the correctly rounded one unless the exact
//! value lies within about 10⁻¹⁴ (relative) of a point halfway between two 10-digit
//! numbers. For [`power`] the bound is about 10⁻¹³, because the error of the base is
//! multiplied by `x`.
//!
//! Where a function is ill-conditioned near 1, it takes the distance from 1 exactly, so
//! no digits are lost: [`ln`], [`log10`], [`power`] for a base near 1, [`asin`],
//! [`acos`], [`acosh`] and [`atanh`].
//!
//! A result above `9.999999999E99` in magnitude, or too large for `f64`, becomes
//! `±9.999999999E99` and sets `overflow`. A result below `1E-99` in magnitude becomes 0,
//! which is not reported.
//!
//! # Angles
//!
//! [`sin`], [`cos`] and [`tan`] reduce the angle exactly before they compute:
//!
//! - In DEG and GRAD the angle is reduced in decimal to its quadrant, whatever its size.
//!   Multiples of a right angle give exact results: `sin 180°` is 0 and `cos 90°` is 0.
//! - In RAD, an angle from 1 up to (not including) 10⁸ is reduced by a multiple of π/2
//!   held to 29 decimals. The results are right near multiples of π/2, even though the
//!   calculator's own π, [`PI`], has only 10 digits.
//! - A RAD angle of 10⁸ or more is converted to `f64` first, so the result is accurate
//!   only to about `x × 10⁻¹⁶` (absolute), and its last digits can be wrong.
//!
//! # Examples
//!
//! ```
//! use hp15c_core::math::sci::{power, sin};
//! use hp15c_core::{AngleMode, Real};
//!
//! // A right angle in degrees is reduced exactly.
//! assert_eq!(sin(Real::from(180_u8), AngleMode::Deg).value, Real::ZERO);
//! // A power above the range clamps and sets the flag.
//! let big = power(Real::from(10_u8), Real::from(100_u8))?;
//! assert!(big.overflow);
//! assert_eq!(big.value, "9.999999999e99".parse()?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use super::angle;
use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use crate::op::AngleMode;
use std::f64::consts::PI as F64_PI;

/// The number π rounded to 10 digits, `3.141592654`, as the calculator holds it.
///
/// This is about 4.1×10⁻¹⁰ above the true π. [`sin`] and [`cos`] take it as the number it
/// is, and do not correct for the difference.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::{PI, sin};
/// use hp15c_core::AngleMode;
///
/// assert_eq!(PI.to_string(), "3.141592654E0");
/// // The sine of π is not zero, because the held π is not quite π.
/// let s = sin(PI, AngleMode::Rad).value;
/// assert_eq!(s.to_string(), "-4.102067615E-10");
/// ```
pub const PI: Real = Real::from_parts(3_141_592_654, 0);

/// Returns `x²`, rounded to 10 digits.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::square;
/// use hp15c_core::Real;
///
/// // 1.000000001² is 1.000000002000000001 before rounding.
/// let x: Real = "1.000000001".parse()?;
/// assert_eq!(square(x).value, "1.000000002".parse()?);
///
/// // A square above the range clamps and sets the flag.
/// let big = square("1e50".parse()?);
/// assert!(big.overflow);
/// assert_eq!(big.value, "9.999999999e99".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn square(x: Real) -> Arith {
    x.times(x)
}

/// Returns the square root of `x`, rounded to 10 digits.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is negative.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::sqrt;
/// use hp15c_core::{Error, Real};
///
/// assert_eq!(sqrt(Real::from(2_u8))?.value.to_string(), "1.414213562E0");
/// assert_eq!(sqrt(-Real::from(4_u8)), Err(Error::ImproperMath));
/// # Ok::<(), Error>(())
/// ```
pub fn sqrt(x: Real) -> Result<Arith, Error> {
    x.sqrt().map(Arith::exact)
}

/// Returns `1 / x`, rounded to 10 digits.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::reciprocal;
/// use hp15c_core::{Error, Real};
///
/// assert_eq!(reciprocal(Real::from(3_u8))?.value.to_string(), "3.333333333E-1");
/// assert_eq!(reciprocal(Real::ZERO), Err(Error::ImproperMath));
/// # Ok::<(), Error>(())
/// ```
pub fn reciprocal(x: Real) -> Result<Arith, Error> {
    Real::ONE.divided_by(x)
}

/// Returns `eˣ`, rounded to 10 digits.
///
/// From `x = 230.2585093` up the result is above `9.999999999E99`, so it clamps and sets
/// `overflow`. Below about `x = −227.9559` (`ln 1E-99`) the result is below `1E-99` and
/// becomes 0.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::exp;
/// use hp15c_core::Real;
///
/// assert_eq!(exp(Real::ONE).value.to_string(), "2.718281828E0");
///
/// let large = exp(Real::from(231_u8));
/// assert!(large.overflow);
/// // The underflow is not reported.
/// let small = exp(-Real::from(231_u8));
/// assert!(small.value.is_zero() && !small.overflow);
/// ```
pub fn exp(x: Real) -> Arith {
    rounded(x.to_f64().exp())
}

/// Returns the natural logarithm of `x`, rounded to 10 digits.
///
/// Near 1 the result keeps all its digits, because `x − 1` is formed exactly.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero or negative.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::ln;
/// use hp15c_core::{Error, Real};
///
/// assert_eq!(ln(Real::from(10_u8))?.value.to_string(), "2.302585093E0");
/// // Converting 1.000000001 to binary would lose these digits.
/// let x: Real = "1.000000001".parse()?;
/// assert_eq!(ln(x)?.value.to_string(), "9.999999995E-10");
/// assert_eq!(ln(Real::ZERO), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn ln(x: Real) -> Result<Arith, Error> {
    if x.is_zero() || x.is_negative() {
        return Err(Error::ImproperMath);
    }
    Real::from_f64(ln_f64(x))
}

/// Returns `ln x` in `f64` for a positive `x`.
///
/// Near 1 the offset `x − 1` is exact in `Real` and `ln_1p` keeps the digits that
/// converting `x` to `f64` would lose.
fn ln_f64(x: Real) -> f64 {
    match near_one(x) {
        Some(offset) => offset.to_f64().ln_1p(),
        None => x.to_f64().ln(),
    }
}

/// Returns `x − 1` when `x` lies in [0.5, 1.5], where the subtraction is exact in `Real`.
fn near_one(x: Real) -> Option<Real> {
    let offset = x.minus(Real::ONE).value;
    (offset.abs() <= Real::HALF).then_some(offset)
}

/// Returns `10ˣ`, rounded to 10 digits.
///
/// From `x = 100` up the result clamps to `9.999999999E99` and sets `overflow`. A result
/// below `1E-99` becomes 0.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::exp10;
/// use hp15c_core::Real;
///
/// let half: Real = "0.5".parse()?;
/// assert_eq!(exp10(half).value.to_string(), "3.162277660E0");
/// assert!(exp10(Real::from(100_u8)).overflow);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn exp10(x: Real) -> Arith {
    rounded(10f64.powf(x.to_f64()))
}

/// Returns the base-10 logarithm of `x`, rounded to 10 digits.
///
/// Near 1 the result keeps all its digits, because `x − 1` is formed exactly.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero or negative.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::log10;
/// use hp15c_core::{Error, Real};
///
/// assert_eq!(log10(Real::from(1000_u16))?.value, Real::from(3_u8));
/// assert_eq!(log10(Real::from(2_u8))?.value.to_string(), "3.010299957E-1");
/// assert_eq!(log10(-Real::ONE), Err(Error::ImproperMath));
/// # Ok::<(), Error>(())
/// ```
pub fn log10(x: Real) -> Result<Arith, Error> {
    if x.is_zero() || x.is_negative() {
        return Err(Error::ImproperMath);
    }
    Real::from_f64(match near_one(x) {
        Some(offset) => offset.to_f64().ln_1p() / std::f64::consts::LN_10,
        None => x.to_f64().log10(),
    })
}

fn is_odd_integer(x: Real) -> bool {
    x.to_i64().is_some_and(|n| n % 2 != 0)
}

/// Returns `y` raised to the power `x`, rounded to 10 digits.
///
/// A negative `y` is allowed when `x` is an integer. The result is negative if `x` is odd
/// and positive if it is even. Zero raised to a positive `x` is 0. For a base with `|y|`
/// within 0.25 of 1, the power is computed from the exact distance `y − 1`, so a large
/// `x` does not magnify the error of converting `y` to binary.
///
/// A result outside the range clamps and sets `overflow`, or becomes 0 below `1E-99`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `y` is zero and `x` is not positive, or if `y` is
/// negative and `x` is not an integer.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::power;
/// use hp15c_core::{Error, Real};
///
/// let two = Real::from(2_u8);
/// let three = Real::from(3_u8);
/// assert_eq!(power(-two, three)?.value, -Real::from(8_u8));
/// assert_eq!(power(-two, two)?.value, Real::from(4_u8));
/// assert_eq!(power(-two, "0.5".parse()?), Err(Error::ImproperMath));
///
/// // (1 + 10⁻⁹)^(10⁹) is close to e, and needs every digit of the base.
/// let base: Real = "1.000000001".parse()?;
/// let exponent: Real = "1e9".parse()?;
/// assert_eq!(power(base, exponent)?.value.to_string(), "2.718281827E0");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn power(y: Real, x: Real) -> Result<Arith, Error> {
    if y.is_zero() {
        return if x.is_zero() || x.is_negative() {
            Err(Error::ImproperMath)
        } else {
            Ok(Arith::exact(Real::ZERO))
        };
    }
    if y.is_negative() && !x.is_integer() {
        return Err(Error::ImproperMath);
    }
    let base = y.abs();
    let xf = x.to_f64();
    // Near 1 the offset `y − 1` is exact, which keeps ln(y) accurate for large `x`.
    let offset = base.minus(Real::ONE).value;
    let magnitude = if offset.abs() < Real::from_scaled(25, -2) {
        (xf * offset.to_f64().ln_1p()).exp()
    } else {
        base.to_f64().powf(xf)
    };
    let negative = y.is_negative() && is_odd_integer(x);
    // The firmware rounds an exact tie either way, as its own logarithm happens to err. Ties
    // to even agree with it more often than ties away from zero: for 5^15, 55^6 and most
    // squares, though not for 65^6.
    Real::from_f64_ties_even(if negative { -magnitude } else { magnitude })
}

/// Returns `x` percent of `y`, which is `y × x / 100`, rounded once to 10 digits.
///
/// The product is formed exactly, so `y = 1E99` with `x = 100` gives `1E99` without
/// overflow in between.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::percent;
/// use hp15c_core::Real;
///
/// assert_eq!(percent(Real::from(200_u8), Real::from(15_u8)).value, Real::from(30_u8));
///
/// // Multiplying by 100 first would overflow.
/// let y: Real = "1e99".parse()?;
/// let all = percent(y, Real::from(100_u8));
/// assert!(!all.overflow);
/// assert_eq!(all.value, y);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn percent(y: Real, x: Real) -> Arith {
    if y.is_zero() || x.is_zero() {
        return Arith::exact(Real::ZERO);
    }
    let magnitude = u128::from(y.mantissa()) * u128::from(x.mantissa());
    // Each mantissa is scaled by 10^9; dividing by 100 lowers the exponent by 2.
    let exp10 = i32::from(y.exponent()) + i32::from(x.exponent()) - 18 - 2;
    Real::from_wide(y.is_negative() != x.is_negative(), magnitude, exp10)
}

/// Returns the percentage change from `y` to `x`: `100 × (x − y) / y`, rounded to 10
/// digits.
///
/// The difference `x − y` is rounded to 10 digits, and then the quotient. So the result
/// can differ in the last digit from the exact value. When `x − y` is outside the range,
/// because `x` and `y` are large and have opposite signs, the quotient is formed as
/// `x / y − 1`, which rounds twice as well. A result outside the range clamps and sets
/// `overflow`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `y` is zero.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::percent_change;
/// use hp15c_core::{Error, Real};
///
/// let (old, new): (Real, Real) = ("15.76".parse()?, "14.12".parse()?);
/// assert_eq!(percent_change(old, new)?.value.to_string(), "-1.040609137E1");
/// assert_eq!(percent_change(Real::ZERO, new), Err(Error::ImproperMath));
///
/// // 9E99 − (−9E99) is out of range, but the change is still −200 %.
/// let big: Real = "9e99".parse()?;
/// let change = percent_change(-big, big)?;
/// assert!(!change.overflow);
/// assert_eq!(change.value, -Real::from(200_u8));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn percent_change(y: Real, x: Real) -> Result<Arith, Error> {
    // The quotient (x − y) / y is rounded first and then scaled by 100, which only shifts
    // the exponent, so a result that fits never overflows on the way.
    let diff = x.minus(y);
    let q = if diff.overflow {
        // x − y does not fit (X and Y are large with opposite signs): use x/y − 1.
        x.divided_by(y)?.and_then(|ratio| ratio.minus(Real::ONE))
    } else {
        diff.value.divided_by(y)?
    };
    Ok(q.and_then(|q| q.times(Real::from(100_u8))))
}

/// Returns the angle units per full turn and per quadrant, or `None` for radians.
fn turn(mode: AngleMode) -> Option<(u64, u64)> {
    match mode {
        AngleMode::Deg => Some((360, 90)),
        AngleMode::Grad => Some((400, 100)),
        AngleMode::Rad => None,
    }
}

/// Returns `|x|` modulo `period`, computed exactly in decimal.
///
/// `x` must not be negative and `period` must be at least 100: a number below 100 is
/// returned as it is, without reduction.
fn reduce(x: Real, period: u64) -> Real {
    if x.is_zero() {
        return x;
    }
    let e = i32::from(x.exponent());
    let m = u128::from(x.mantissa());
    let period = u128::from(period);
    if e >= 9 {
        // An integer, m × 10^(e − 9).
        let mut pow = 1u128;
        for _ in 0..e - 9 {
            pow = pow * 10 % period;
        }
        let r = (m % period) * pow % period;
        return Real::from_scaled(u64::try_from(r).or_invariant(0), 0);
    }
    let decimals = 9 - e;
    if decimals >= 8 {
        // Below 100, so already reduced.
        return x;
    }
    let modulus = period * 10u128.pow(u32::try_from(decimals).or_invariant(0));
    Real::from_scaled(u64::try_from(m % modulus).or_invariant(0), -decimals)
}

/// Returns the sine and cosine of `x` in the given angle mode, as `f64`.
///
/// In DEG and GRAD the angle is reduced exactly in decimal to its quadrant first, so the
/// values at multiples of a quadrant are exact: `sin 180°` is `0` and `cos 90°` is `0`.
/// In RAD, an angle from 1 to below 10^8 is reduced by an exact subtraction of a multiple
/// of π/2 (held to 29 decimals), so the result is right near multiples of π/2 even
/// though π is held to 10 digits. Angles of 10^8 and above use the plain `f64`
/// functions, which are accurate only to the precision of the angle's `f64` value.
/// Rotation, polar conversions and the tangent build on this.
pub(crate) fn sin_cos(x: Real, mode: AngleMode) -> (f64, f64) {
    let Some((period, quarter)) = turn(mode) else {
        return match reduce_radians(x.abs()) {
            Some((quadrant, r)) => {
                let (s, c) = angle::rotate(quadrant, r.sin(), r.cos());
                (if x.is_negative() { -s } else { s }, c)
            }
            None => {
                let v = x.to_f64();
                (v.sin(), v.cos())
            }
        };
    };
    let (quadrant, rem) = fold(x.abs(), period, quarter);
    // Above half a quadrant, work with the complement: `quarter − rem` is exact in
    // `Real`, and the f64 angle then never exceeds 45° (50 grad), where converting a
    // decimal angle to radians loses no digits that matter.
    let step = Real::from_scaled(quarter, 0);
    let flipped = rem > Real::from_scaled(quarter / 2, 0);
    let rem = if flipped { step.minus(rem).value } else { rem };
    let (s0, c0) = if rem.is_zero() {
        if flipped { (1.0, 0.0) } else { (0.0, 1.0) }
    } else {
        let units = rem.to_f64();
        let radians = if period == 360 {
            units.to_radians()
        } else {
            units * (F64_PI / 200.0)
        };
        let (s, c) = radians.sin_cos();
        if flipped { (c, s) } else { (s, c) }
    };
    let (s, c) = angle::rotate(quadrant, s0, c0);
    (if x.is_negative() { -s } else { s }, c)
}

/// Reduces a radian angle `x ≥ 1` below [`angle::RADIAN_REDUCTION_LIMIT`] to
/// `x = k·π/2 + r` with |r| ≤ π/4, returning `k` and `r` as `f64`.
///
/// The subtraction is exact decimal arithmetic with π/2 held to 29 decimals, so the
/// digits of `x` that `f64` cannot hold are not lost near a multiple of π/2. Returns
/// `None` for `x < 1` (no reduction needed) and for `x ≥ 10^8`.
fn reduce_radians(x: Real) -> Option<(u128, f64)> {
    if x < Real::ONE || x >= Real::from_scaled(angle::RADIAN_REDUCTION_LIMIT, 0) {
        return None;
    }
    // x = mantissa × 10^(e − 9), so x × 10^29 = mantissa × 10^(e + 20), at most 10^37.
    let shift = u32::try_from(i32::from(x.exponent()) + 20).ok()?;
    let scaled = u128::from(x.mantissa()).checked_mul(10u128.checked_pow(shift)?)?;
    Some(angle::reduce_by_half_pi(scaled, angle::HALF_PI_E29, 29))
}

/// Splits `x` (not negative) into a quadrant number 0 to 3 and the remainder within it.
fn fold(x: Real, period: u64, quarter: u64) -> (u128, Real) {
    let mut rem = reduce(x, period);
    let step = Real::from_scaled(quarter, 0);
    let mut quadrant = 0;
    while quadrant < 3 && rem >= step {
        rem = rem.minus(step).value;
        quadrant += 1;
    }
    (quadrant, rem)
}

/// Returns the sine of `x`, an angle in `mode` units, rounded to 10 digits.
///
/// In DEG and GRAD the angle is reduced exactly, so multiples of a right angle give exact
/// results. See the [module docs](self#angles) for the reduction of radian angles and for
/// accuracy.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::sin;
/// use hp15c_core::{AngleMode, Real};
///
/// let sin_deg = |degrees: u16| sin(Real::from(degrees), AngleMode::Deg).value;
/// // The sine of 180° is exactly zero and the sine of 30° exactly one half.
/// assert_eq!(sin_deg(180), Real::ZERO);
/// assert_eq!(sin_deg(30), "0.5".parse()?);
/// // 100 grad is a right angle.
/// assert_eq!(sin(Real::from(100_u8), AngleMode::Grad).value, Real::ONE);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn sin(x: Real, mode: AngleMode) -> Arith {
    rounded(sin_cos(x, mode).0)
}

/// Returns the cosine of `x`, an angle in `mode` units, rounded to 10 digits.
///
/// The angle is reduced as for [`sin`].
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::cos;
/// use hp15c_core::{AngleMode, Real};
///
/// assert_eq!(cos(Real::from(90_u8), AngleMode::Deg).value, Real::ZERO);
/// // In RAD, the held π/2 is a little above the true one.
/// let half_pi: Real = "1.570796327".parse()?;
/// let c = cos(half_pi, AngleMode::Rad).value;
/// assert_eq!(c.to_string(), "-2.051033808E-10");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cos(x: Real, mode: AngleMode) -> Arith {
    rounded(sin_cos(x, mode).1)
}

/// Returns the tangent of `x`, an angle in `mode` units, rounded to 10 digits.
///
/// The angle is reduced as for [`sin`].
///
/// In DEG and GRAD at an odd multiple of a right angle (90°, 270°, 100 grad), where the
/// cosine is exactly zero, the result is `+9.999999999E99` with `overflow` set, whatever
/// the sign of the angle. In RAD no angle is special: the result is the sine over the
/// cosine of the reduced angle, and it is finite.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::tan;
/// use hp15c_core::{AngleMode, Real};
///
/// assert_eq!(tan(Real::from(45_u8), AngleMode::Deg).value, Real::ONE);
///
/// let pole = tan(-Real::from(90_u8), AngleMode::Deg);
/// assert!(pole.overflow);
/// assert_eq!(pole.value, "9.999999999e99".parse()?);
///
/// // The held π/2 is not a pole.
/// let half_pi: Real = "1.570796327".parse()?;
/// let t = tan(half_pi, AngleMode::Rad);
/// assert_eq!(t.value.to_string(), "-4.875590038E9");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn tan(x: Real, mode: AngleMode) -> Arith {
    let (s, c) = sin_cos(x, mode);
    // The poles give +9.999999999E99 whatever the sign of the angle. Hardware checks 13
    // and 110.
    if mode != AngleMode::Rad && c == 0.0 {
        return rounded(f64::INFINITY);
    }
    rounded(s / c)
}

/// Converts an angle in radians to the units of `mode` and rounds it.
#[track_caller]
pub(crate) fn from_radians(radians: f64, mode: AngleMode) -> Arith {
    rounded(match mode {
        AngleMode::Rad => radians,
        AngleMode::Deg => radians.to_degrees(),
        AngleMode::Grad => radians * (200.0 / F64_PI),
    })
}

/// Rounds an `f64` that is never NaN to 10 digits, clamping a result out of range.
///
/// `Real::from_f64` fails only for NaN, which the callers cannot produce from a `Real`.
/// The fallback is counted as a broken invariant and gives 0.
#[track_caller]
pub(crate) fn rounded(value: f64) -> Arith {
    Real::from_f64(value).or_invariant(Arith::exact(Real::ZERO))
}

/// Returns `cos⁻¹ |x|` in radians for `|x| ≤ 1`.
///
/// Near 1 the distance `1 − |x|` is exact in `Real`, and `cos⁻¹(1 − d) = 2 sin⁻¹(√(d/2))`
/// keeps the digits that converting `x` to `f64` would lose.
fn acos_abs(x: Real) -> f64 {
    let d = Real::ONE.minus(x.abs()).value;
    if d <= Real::HALF {
        2.0 * (d.to_f64() / 2.0).sqrt().asin()
    } else {
        x.abs().to_f64().acos()
    }
}

/// Returns the arcsine of `x`, as an angle in `mode` units, rounded to 10 digits.
///
/// The angle lies in −90° to 90° (−100 to 100 grad, −π/2 to π/2). Near ±1 the result
/// keeps all its digits, because `1 − |x|` is formed exactly.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| > 1`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::asin;
/// use hp15c_core::{AngleMode, Error, Real};
///
/// assert_eq!(asin("0.5".parse()?, AngleMode::Deg)?.value, Real::from(30_u8));
/// // 0.9999999999 is 10⁻¹⁰ below 1, and the angle is 1.57078… rather than π/2.
/// let x: Real = "0.9999999999".parse()?;
/// assert_eq!(asin(x, AngleMode::Rad)?.value.to_string(), "1.570782185E0");
/// assert_eq!(asin(Real::from(2_u8), AngleMode::Deg), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn asin(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    if x.abs() > Real::ONE {
        return Err(Error::ImproperMath);
    }
    let magnitude = if x.abs() >= Real::HALF {
        std::f64::consts::FRAC_PI_2 - acos_abs(x)
    } else {
        x.abs().to_f64().asin()
    };
    Ok(from_radians(
        if x.is_negative() {
            -magnitude
        } else {
            magnitude
        },
        mode,
    ))
}

/// Returns the arccosine of `x`, as an angle in `mode` units, rounded to 10 digits.
///
/// The angle lies in 0° to 180° (0 to 200 grad, 0 to π). Near ±1 the result keeps all its
/// digits, because `1 − |x|` is formed exactly.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| > 1`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::acos;
/// use hp15c_core::{AngleMode, Error, Real};
///
/// assert_eq!(acos(-Real::ONE, AngleMode::Deg)?.value, Real::from(180_u8));
/// // Two thirds of a right angle is 66.67 grad.
/// let half: Real = "0.5".parse()?;
/// assert_eq!(acos(half, AngleMode::Grad)?.value.to_string(), "6.666666667E1");
/// // Near 1 the angle is tiny and keeps its digits.
/// let x: Real = "0.9999999999".parse()?;
/// assert_eq!(acos(x, AngleMode::Rad)?.value.to_string(), "1.414213562E-5");
/// assert_eq!(acos(Real::from(2_u8), AngleMode::Deg), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn acos(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    if x.abs() > Real::ONE {
        return Err(Error::ImproperMath);
    }
    let magnitude = acos_abs(x);
    Ok(from_radians(
        if x.is_negative() {
            F64_PI - magnitude
        } else {
            magnitude
        },
        mode,
    ))
}

/// Returns the arctangent of `x`, as an angle in `mode` units, rounded to 10 digits.
///
/// The angle lies between −90° and 90° (−100 and 100 grad, −π/2 and π/2).
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::atan;
/// use hp15c_core::{AngleMode, Real};
///
/// assert_eq!(atan(Real::ONE, AngleMode::Grad).value, Real::from(50_u8));
/// // The angle is below 90° for every `x`, but rounds to 90° for a large one.
/// let huge: Real = "1e99".parse()?;
/// assert_eq!(atan(huge, AngleMode::Deg).value, Real::from(90_u8));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn atan(x: Real, mode: AngleMode) -> Arith {
    from_radians(x.to_f64().atan(), mode)
}

/// Returns the hyperbolic sine of `x`, rounded to 10 digits.
///
/// From about `|x| = 230.9517` the magnitude is above `9.999999999E99`, so the result
/// clamps to `±9.999999999E99` and sets `overflow`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::sinh;
/// use hp15c_core::Real;
///
/// assert_eq!(sinh(Real::ONE).value.to_string(), "1.175201194E0");
/// let large = sinh(-Real::from(231_u8));
/// assert!(large.overflow);
/// assert_eq!(large.value, "-9.999999999e99".parse()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn sinh(x: Real) -> Arith {
    rounded(x.to_f64().sinh())
}

/// Returns the hyperbolic cosine of `x`, rounded to 10 digits.
///
/// From about `|x| = 230.9517` the result is above `9.999999999E99`, so it clamps and
/// sets `overflow`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::cosh;
/// use hp15c_core::Real;
///
/// assert_eq!(cosh(Real::ONE).value.to_string(), "1.543080635E0");
/// // The hyperbolic cosine is even, so a large negative `x` overflows to +9.999999999E99.
/// let large = cosh(-Real::from(231_u8));
/// assert!(large.overflow);
/// assert_eq!(large.value, "9.999999999e99".parse()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cosh(x: Real) -> Arith {
    rounded(x.to_f64().cosh())
}

/// Returns the hyperbolic tangent of `x`, rounded to 10 digits.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::tanh;
/// use hp15c_core::Real;
///
/// assert_eq!(tanh(Real::ONE).value.to_string(), "7.615941560E-1");
/// // The result is exactly 1 for a large `x`, once rounded to 10 digits.
/// assert_eq!(tanh(Real::from(20_u8)).value, Real::ONE);
/// ```
pub fn tanh(x: Real) -> Arith {
    rounded(x.to_f64().tanh())
}

/// Returns the inverse hyperbolic sine of `x`, rounded to 10 digits.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::asinh;
/// use hp15c_core::Real;
///
/// assert_eq!(asinh(Real::ONE).value.to_string(), "8.813735870E-1");
/// ```
pub fn asinh(x: Real) -> Arith {
    rounded(x.to_f64().asinh())
}

/// Returns the inverse hyperbolic cosine of `x`, rounded to 10 digits.
///
/// Near 1 the result keeps all its digits, because `x − 1` is formed exactly.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x < 1`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::acosh;
/// use hp15c_core::{Error, Real};
///
/// assert_eq!(acosh(Real::from(2_u8))?.value.to_string(), "1.316957897E0");
/// let x: Real = "1.000000001".parse()?;
/// assert_eq!(acosh(x)?.value.to_string(), "4.472135955E-5");
/// assert_eq!(acosh("0.5".parse()?), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn acosh(x: Real) -> Result<Arith, Error> {
    if x < Real::ONE {
        return Err(Error::ImproperMath);
    }
    let value = match x.minus(Real::ONE).value {
        // cosh⁻¹(1 + d) = ln(1 + d + √(d(d + 2))), with d exact.
        d if d <= Real::ONE => {
            let d = d.to_f64();
            (d + (d * (d + 2.0)).sqrt()).ln_1p()
        }
        _ => x.to_f64().acosh(),
    };
    Real::from_f64(value)
}

/// Returns the inverse hyperbolic tangent of `x`, rounded to 10 digits.
///
/// Near ±1 the result keeps all its digits, because `1 − |x|` is formed exactly. At ±1
/// itself the function is infinite: the result clamps to `±9.999999999E99` and sets
/// `overflow`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| > 1`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::atanh;
/// use hp15c_core::{Error, Real};
///
/// let x: Real = "0.9999999999".parse()?;
/// assert_eq!(atanh(x)?.value.to_string(), "1.185949906E1");
///
/// let infinite = atanh(Real::ONE)?;
/// assert!(infinite.overflow);
/// assert_eq!(infinite.value, "9.999999999e99".parse()?);
/// assert_eq!(atanh("1.5".parse()?), Err(Error::ImproperMath));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn atanh(x: Real) -> Result<Arith, Error> {
    if x.abs() > Real::ONE {
        return Err(Error::ImproperMath);
    }
    if x.abs() == Real::ONE {
        // The original firmware overflows here, with the sign of x.
        return Ok(Real::from_wide(x.is_negative(), 1, 200));
    }
    let d = Real::ONE.minus(x.abs()).value;
    let magnitude = if d <= Real::HALF {
        // tanh⁻¹ x = ½ ln(1 + 2x / (1 − x)), with 1 − x exact.
        0.5 * (2.0 * x.abs().to_f64() / d.to_f64()).ln_1p()
    } else {
        x.abs().to_f64().atanh()
    };
    Real::from_f64(if x.is_negative() {
        -magnitude
    } else {
        magnitude
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::r;

    fn n(v: u64) -> Real {
        r(false, v, 0)
    }

    #[test]
    fn a_nan_is_counted_as_an_internal_error_and_gives_zero() {
        let _no_panic = crate::invariant::NoPanic::new();
        let before = crate::invariant::fallback_count();
        assert_eq!(rounded(f64::NAN), Arith::exact(Real::ZERO));
        assert_eq!(crate::invariant::fallback_count().wrapping_sub(before), 1);
        // A finite value takes no fallback.
        assert_eq!(rounded(0.5), Arith::exact(Real::HALF));
        assert_eq!(crate::invariant::fallback_count().wrapping_sub(before), 1);
    }

    #[test]
    fn exact_trig_values() {
        let deg = AngleMode::Deg;
        assert_eq!(sin(n(180), deg).value, Real::ZERO);
        assert_eq!(sin(n(360), deg).value, Real::ZERO);
        assert_eq!(sin(n(30), deg).value, r(false, 5, -1));
        assert_eq!(cos(n(90), deg).value, Real::ZERO);
        assert_eq!(cos(n(60), deg).value, r(false, 5, -1));
        assert_eq!(sin(r(true, 90, 0), deg).value, r(true, 1, 0));
        assert_eq!(cos(n(180), deg).value, r(true, 1, 0));
        // Huge angles reduce exactly: 3.6E20 = 360 × 10^18.
        assert_eq!(sin(r(false, 36, 19), deg).value, Real::ZERO);
        assert_eq!(sin(n(200), AngleMode::Grad).value, Real::ZERO);
        assert_eq!(cos(n(100), AngleMode::Grad).value, Real::ZERO);
        // Fractional angles reduce exactly as well.
        assert_eq!(sin(r(false, 1800000000, -7), deg).value, Real::ZERO);
    }

    #[test]
    fn tangent_poles() {
        let t = tan(n(90), AngleMode::Deg);
        assert!(t.overflow);
        assert_eq!(t.value.to_string(), "9.999999999E99");
        // Hardware check 110: 90 CHS TAN overflows positive.
        let t = tan(r(true, 90, 0), AngleMode::Deg);
        assert!(t.overflow && !t.value.is_negative());
        assert_eq!(t.value.to_string(), "9.999999999E99");
        // Hardware check 13: the other poles follow the same rule.
        let t = tan(r(true, 270, 0), AngleMode::Deg);
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(n(270), AngleMode::Deg);
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(n(100), AngleMode::Grad);
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(r(true, 100, 0), AngleMode::Grad);
        assert!(t.overflow && !t.value.is_negative());
        assert!(!tan(n(90), AngleMode::Rad).overflow);
        assert_eq!(tan(n(45), AngleMode::Deg).value, n(1));
        assert_eq!(tan(n(180), AngleMode::Deg).value, Real::ZERO);
    }

    #[test]
    fn radians_are_not_special() {
        let s = sin(PI, AngleMode::Rad).value;
        assert_eq!(s.to_string(), "-4.102067615E-10");
    }

    /// Powers that lie exactly between two 10-digit numbers, with what the original firmware
    /// gives. It gives 7541889063 for 65^6, which is the one of these that differs.
    #[test]
    fn powers_that_are_exact_ties() {
        for (y, x, digits) in [
            (5_u32, 15_u32, "3051757812"),
            (55, 6, "2768064062"),
            (105, 5, "1276281562"),
            (125, 5, "3051757812"),
            (145, 5, "6409734062"),
            (65, 6, "7541889062"),
        ] {
            let power = power(Real::from(y), Real::from(x)).unwrap().value;
            assert_eq!(power.digits(), digits, "{y}^{x}");
        }
    }

    #[test]
    fn powers() {
        assert_eq!(power(n(2), n(3)).unwrap().value, n(8));
        assert_eq!(power(r(true, 2, 0), n(3)).unwrap().value, r(true, 8, 0));
        assert_eq!(power(r(true, 2, 0), n(2)).unwrap().value, n(4));
        assert_eq!(power(n(10), r(true, 1, 0)).unwrap().value, r(false, 1, -1));
        assert_eq!(power(Real::ZERO, n(2)).unwrap().value, Real::ZERO);
        assert_eq!(power(Real::ZERO, Real::ZERO), Err(Error::ImproperMath));
        assert_eq!(
            power(r(true, 2, 0), r(false, 5, -1)),
            Err(Error::ImproperMath)
        );
        assert!(power(n(10), n(100)).unwrap().overflow);
        // 1.000000001 ^ 1E9 = e^(1 - 5E-10 + ...) = 2.718281827...
        let big = power(r(false, 1_000_000_001, -9), n(1_000_000_000))
            .unwrap()
            .value;
        assert_eq!(big.to_string(), "2.718281827E0");
    }

    #[test]
    fn percentages() {
        assert_eq!(percent(r(false, 1576, -2), n(6)).value, r(false, 9456, -4));
        assert_eq!(
            percent_change(r(false, 1576, -2), r(false, 1412, -2))
                .unwrap()
                .value
                .to_string(),
            "-1.040609137E1"
        );
        assert_eq!(percent_change(Real::ZERO, n(1)), Err(Error::ImproperMath));
    }

    #[test]
    fn inverse_functions_in_angle_modes() {
        assert_eq!(asin(r(false, 5, -1), AngleMode::Deg).unwrap().value, n(30));
        assert_eq!(atan(n(1), AngleMode::Grad).value, n(50));
        assert_eq!(acos(n(2), AngleMode::Deg), Err(Error::ImproperMath));
        assert_eq!(acosh(r(false, 5, -1)), Err(Error::ImproperMath));
        assert_eq!(atanh(n(2)), Err(Error::ImproperMath));
        assert_eq!(acosh(n(1)).unwrap().value, Real::ZERO);
    }

    #[test]
    fn atanh_overflows_at_its_poles() {
        for (x, expected) in [(n(1), Real::MAX), (-n(1), -Real::MAX)] {
            let result = atanh(x).unwrap();
            assert_eq!(result.value, expected);
            assert!(result.overflow);
        }
    }

    #[test]
    fn ill_conditioned_points_keep_all_digits() {
        let near_one = r(false, 1_000_000_001, -9);
        assert_eq!(ln(near_one).unwrap().value.to_string(), "9.999999995E-10");
        assert_eq!(
            log10(near_one).unwrap().value.to_string(),
            "4.342944817E-10"
        );
        // 89.9999999 and 179.9999999 degrees are 1E-7 degrees from a quadrant boundary.
        let deg = AngleMode::Deg;
        let almost_90 = r(false, 899_999_999, -7);
        let almost_180 = r(false, 1_799_999_999, -7);
        assert_eq!(cos(almost_90, deg).value.to_string(), "1.745329252E-9");
        assert_eq!(sin(almost_180, deg).value.to_string(), "1.745329252E-9");
        assert_eq!(tan(almost_90, deg).value.to_string(), "5.729577951E8");
        let below_one = r(false, 9_999_999_999, -10);
        let rad = AngleMode::Rad;
        assert_eq!(
            acos(below_one, rad).unwrap().value.to_string(),
            "1.414213562E-5"
        );
        assert_eq!(
            asin(below_one, rad).unwrap().value.to_string(),
            "1.570782185E0"
        );
        assert_eq!(atanh(below_one).unwrap().value.to_string(), "1.185949906E1");
        assert_eq!(
            atanh(-below_one).unwrap().value.to_string(),
            "-1.185949906E1"
        );
        assert_eq!(acosh(near_one).unwrap().value.to_string(), "4.472135955E-5");
        assert_eq!(
            acos(-below_one, rad).unwrap().value.to_string(),
            "3.141578511E0"
        );
    }

    #[test]
    fn radian_reduction_is_exact_near_multiples_of_half_pi() {
        let rad = AngleMode::Rad;
        // The held π/2 is 1.570796327, a little above the true value.
        let half_pi = r(false, 1_570_796_327, -9);
        assert_eq!(tan(half_pi, rad).value.to_string(), "-4.875590038E9");
        // Near the top of the reduced range and at the first unreduced value (10^8).
        // sin(99999999.99) and sin(1E8) were computed with 60-digit arithmetic.
        let inside = r(false, 9_999_999_999, -2);
        assert_eq!(sin(inside, rad).value.to_string(), "9.352262359E-1");
        assert_eq!(sin(-inside, rad).value.to_string(), "-9.352262359E-1");
        assert_eq!(sin(r(false, 1, 8), rad).value.to_string(), "9.316390271E-1");
    }

    #[test]
    fn percentages_do_not_overflow_in_intermediate_steps() {
        let big = r(false, 1, 99);
        let p = percent(big, n(100));
        assert!(!p.overflow);
        assert_eq!(p.value, big);
        let d = percent_change(n(1000), r(false, 5, 99)).unwrap();
        assert!(!d.overflow);
        assert_eq!(d.value, r(false, 5, 98));
        assert_eq!(percent(r(true, 2, 0), n(50)).value, r(true, 1, 0));
        assert!(percent(big, r(false, 1, 99)).overflow);
        // 9E99 and −9E99 differ by more than the largest number, but Δ% is −200.
        let d = percent_change(r(true, 9, 99), r(false, 9, 99)).unwrap();
        assert!(!d.overflow);
        assert_eq!(d.value, r(true, 2, 2));
    }
}
