//! Coordinate, time and angle-unit conversions.
//!
//! Use [`to_polar`] and [`to_rect`] to change between rectangular and polar coordinates,
//! [`to_hms`] and [`to_hours`] to change between decimal hours and the `H.MMSSss` format,
//! and [`to_radians`] and [`to_degrees`] to change the unit of an angle. Only the
//! coordinate conversions depend on an [`AngleMode`]. The `H.MMSSss` format holds hours
//! before the decimal point, then two digits of minutes, two of seconds and the decimals
//! of the seconds, so `1.140420` is 1 hour 14 minutes 4.20 seconds.
//!
//! Except for the `H.MMSSss` conversions, the functions compute in `f64` and round the
//! result to 10 digits, as the functions of [`sci`](super::sci) do. A result above
//! `9.999999999E99` in magnitude becomes `±9.999999999E99` and sets `overflow`.
//!
//! # Examples
//!
//! ```
//! use hp15c_core::Real;
//! use hp15c_core::math::conv::{to_hms, to_hours};
//!
//! let hours: Real = "1.2345".parse()?;
//! // 0.2345 hours is 14 minutes and 4.2 seconds.
//! assert_eq!(to_hms(hours).value, "1.14042".parse()?);
//! assert_eq!(to_hours("1.14042".parse()?).value, hours);
//! # Ok::<(), hp15c_core::ParseRealError>(())
//! ```

use super::sci::{from_radians, sin_cos};
use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use crate::op::AngleMode;

/// The largest number of decimals for which [`to_hours`] uses exact 128-bit integers.
///
/// A number of smaller magnitude, which has more decimals, goes through `scaled`, a `Real`
/// multiplication and a division.
const EXACT_DECIMALS: i32 = 20;

/// Combines two rounded results as a pair, keeping the overflow of either.
fn pair(a: Arith, b: Arith) -> Arith<(Real, Real)> {
    Arith {
        value: (a.value, b.value),
        overflow: a.overflow || b.overflow,
    }
}

/// Returns the polar form `(r, θ)` of the point `(x, y)`, with θ in `mode` units.
///
/// `r` is the distance from the origin. Before rounding, θ lies in (−180°, 180°], which
/// is (−200, 200] grad and (−π, π] radians, so a point on the negative x axis gives +180°
/// and not −180°. A point just below that axis rounds to −180°.
/// The origin gives `(0, 0)`. `overflow` is set if `r` is out of the range.
///
/// # Errors
///
/// Never fails. The `Result` is that of [`Real::from_f64`], which fails only for NaN,
/// and no finite argument gives NaN here.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::to_polar;
/// use hp15c_core::{AngleMode, Real};
///
/// let (x, y) = (Real::from(3_u8), Real::from(4_u8));
/// let (r, theta) = to_polar(x, y, AngleMode::Deg)?.value;
/// assert_eq!(r, Real::from(5_u8));
/// assert_eq!(theta.to_string(), "5.313010235E1");
///
/// // The negative x axis is at +180°.
/// let (_, theta) = to_polar(-Real::ONE, Real::ZERO, AngleMode::Deg)?.value;
/// assert_eq!(theta, Real::from(180_u8));
/// # Ok::<(), hp15c_core::Error>(())
/// ```
pub fn to_polar(x: Real, y: Real, mode: AngleMode) -> Result<Arith<(Real, Real)>, Error> {
    let (xf, yf) = (x.to_f64(), y.to_f64());
    let r = Real::from_f64(xf.hypot(yf))?;
    let theta = from_radians(yf.atan2(xf), mode)?;
    Ok(pair(r, theta))
}

/// Returns the rectangular form `(x, y)` of the point with radius `r` and angle `theta`
/// in `mode` units.
///
/// The angle is reduced exactly, as [`sin`](super::sci::sin) and [`cos`](super::sci::cos)
/// do, so right angles give exact results: `r = 1`, `θ = 90°` gives `x = 0`.
///
/// # Errors
///
/// Never fails. The `Result` is that of [`Real::from_f64`], which fails only for NaN,
/// and no finite argument gives NaN here.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::to_rect;
/// use hp15c_core::{AngleMode, Real};
///
/// // The cosine of 90° is exactly zero, not 6×10⁻¹⁷ as in binary floating point.
/// let (x, y) = to_rect(Real::ONE, Real::from(90_u8), AngleMode::Deg)?.value;
/// assert_eq!((x, y), (Real::ZERO, Real::ONE));
///
/// let (x, y) = to_rect(Real::from(2_u8), Real::from(30_u8), AngleMode::Deg)?.value;
/// assert_eq!(x.to_string(), "1.732050808E0");
/// assert_eq!(y, Real::ONE);
/// # Ok::<(), hp15c_core::Error>(())
/// ```
pub fn to_rect(r: Real, theta: Real, mode: AngleMode) -> Result<Arith<(Real, Real)>, Error> {
    let (s, c) = sin_cos(theta, mode);
    let rf = r.to_f64();
    Ok(pair(Real::from_f64(rf * c)?, Real::from_f64(rf * s)?))
}

/// Splits `|x|` into `(decimals, whole, fraction)` with
/// `|x| = whole + fraction / 10^decimals`.
///
/// Returns `None` if `x` has no fractional part or too many decimals for exact work.
fn split(x: Real) -> Option<(u32, u128, u128)> {
    let decimals = 9 - i32::from(x.exponent());
    if decimals <= 0 || decimals > EXACT_DECIMALS {
        return None;
    }
    let decimals = u32::try_from(decimals).ok()?;
    let scale = 10u128.pow(decimals);
    let mantissa = u128::from(x.mantissa());
    Some((decimals, mantissa / scale, mantissa % scale))
}

/// Multiplies `x` by `num / den`, with the product and the quotient each rounded to 10
/// digits.
///
/// When `num` is a power of ten, the product is exact and the result is rounded once.
fn scaled(x: Real, num: u32, den: u32) -> Arith {
    let product = x.times(Real::from(num));
    match product.value.divided_by(Real::from(den)) {
        Ok(q) => Arith {
            value: q.value,
            overflow: product.overflow || q.overflow,
        },
        // The divisor is never zero; the rounded `f64` quotient is the same value to
        // within the last digit.
        Err(_) => Real::from_f64(x.to_f64() * f64::from(num) / f64::from(den)).unwrap_or(product),
    }
}

/// Performs one pass of the hours-to-minutes conversion: `int(v) + 0.6 × frac(v)`, with
/// the product and the sum each rounded to 10 digits.
///
/// `overflow` is set if either overflows.
fn hms_step(v: Real) -> Arith {
    let scaled = v.fract().times(Real::from_scaled(false, 6, -1));
    let sum = v.trunc().plus(scaled.value);
    Arith {
        value: sum.value,
        overflow: scaled.overflow || sum.overflow,
    }
}

/// Converts decimal hours `x` to the `H.MMSSss` format.
///
/// `1.2345` hours is 1 hour 14 minutes 4.2 seconds, which is `1.140420`. The sign is
/// carried over to the whole value, and an integer is returned unchanged.
///
/// The calculator rounds to 10 digits after each of two steps, one for the minutes and
/// one for the seconds. So the last digit can differ from the exactly rounded result:
/// `1.999999999` hours gives `1.595999999`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::to_hms;
/// use hp15c_core::Real;
///
/// let x: Real = "1.2345".parse()?;
/// assert_eq!(to_hms(x).value, "1.14042".parse()?);
/// // A negative value converts as its magnitude does.
/// assert_eq!(to_hms(-x).value, "-1.14042".parse()?);
///
/// // Just below 2 hours, the result is 1 hour 59 minutes 59.99999 seconds.
/// let almost: Real = "1.999999999".parse()?;
/// assert_eq!(to_hms(almost).value, "1.595999999".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn to_hms(x: Real) -> Arith {
    // This follows a model fitted to five measurements on an original HP-15C (issue 13),
    // with every operation rounded to 10 digits:
    //
    //     step(v) = int(v) + 0.6 × frac(v)
    //     result  = step(step(|x|) × 100) ÷ 100
    //
    // The first step turns the fraction of an hour into minutes and the second turns the
    // fraction of a minute into seconds. It is not the calculator's actual routine. The
    // five measurements were all positive values above 1 with at most ten digits; an
    // original HP-15C also gives −1.3, 0.3 and 1E15 for −1.5, 0.5 and 1E15 (2026-12-09),
    // which covers negative `x`, `|x|` below 1 and `|x|` so large that `step(|x|) × 100`
    // needs more than 10 digits. The conversion runs on `|x|` and the sign is restored.
    // With this model 59 minutes 60 seconds never appears: 1.999999999 gives 1.595999999.
    if x.is_integer() {
        return Arith {
            value: x,
            overflow: false,
        };
    }
    let hundred = Real::from(100_u8);
    let first = hms_step(x.abs());
    let minutes = first.value.times(hundred);
    let second = hms_step(minutes.value);
    let overflow = first.overflow || minutes.overflow || second.overflow;
    // Dividing by 100 only lowers the exponent by 2, exactly, so a product with 0.01
    // gives the same digits and cannot fail.
    let quotient = second.value.times(Real::from_scaled(false, 1, -2));
    Arith {
        value: if x.is_negative() {
            -quotient.value
        } else {
            quotient.value
        },
        overflow: overflow || quotient.overflow,
    }
}

/// Converts a time in the `H.MMSSss` format to decimal hours.
///
/// `1.140420` is `1.2345`. This is the inverse of [`to_hms`], up to the rounding of that
/// function. The minutes and the seconds are not checked to be below 60, and the sign
/// applies to the whole value. The result is rounded once from the exact value.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::{to_hms, to_hours};
/// use hp15c_core::Real;
///
/// assert_eq!(to_hours("1.14042".parse()?).value, "1.2345".parse()?);
/// // 60 minutes are accepted: 1 hour 60 minutes is 2 hours.
/// assert_eq!(to_hours("1.6".parse()?).value, Real::from(2_u8));
///
/// // `to_hms` keeps 9 decimals, so converting back can differ in the last digits.
/// let hms = to_hms("1.999999999".parse()?).value;
/// assert_eq!(to_hours(hms).value, "1.999999997".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn to_hours(x: Real) -> Arith {
    if x.is_integer() {
        return Arith {
            value: x,
            overflow: false,
        };
    }
    let Some((decimals, hours, fraction)) = split(x) else {
        // Below 1E-11 there are only seconds: x·10^4/3600.
        return scaled(x, 10_000, 3600);
    };
    let scale = 10u128.pow(decimals);
    let minutes = fraction * 100 / scale;
    // Seconds as SS.ss, scaled by 10^decimals.
    let seconds = fraction * 10_000 - minutes * 100 * scale;
    // Total seconds over 3600 · scale, as a quotient with 12 extra digits.
    let numerator = hours * 3600 * scale + minutes * 60 * scale + seconds;
    let whole = numerator / 3600;
    let rest = numerator % 3600;
    let extra = 1_000_000_000_000u128;
    let mantissa = whole * extra + rest * extra / 3600;
    let exp10 = -(i32::try_from(decimals).or_invariant(0) + 12);
    Real::from_wide(x.is_negative(), mantissa, exp10)
}

/// Converts an angle `x` in degrees to radians, rounded to 10 digits.
///
/// This does not depend on any angle mode.
///
/// # Errors
///
/// Never fails. The `Result` is that of [`Real::from_f64`], which fails only for NaN,
/// and no finite argument gives NaN here.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::to_radians;
/// use hp15c_core::Real;
///
/// let pi = to_radians(Real::from(180_u8))?.value;
/// assert_eq!(pi.to_string(), "3.141592654E0");
/// # Ok::<(), hp15c_core::Error>(())
/// ```
pub fn to_radians(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().to_radians())
}

/// Converts an angle `x` in radians to degrees, rounded to 10 digits.
///
/// This does not depend on any angle mode.
///
/// # Errors
///
/// Never fails. The `Result` is that of [`Real::from_f64`], which fails only for NaN,
/// and no finite argument gives NaN here.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::conv::to_degrees;
/// use hp15c_core::Real;
///
/// assert_eq!(to_degrees(Real::ONE)?.value.to_string(), "5.729577951E1");
/// // The held π is 4×10⁻¹⁰ too large, which rounding to 10 digits hides.
/// let half_turn = to_degrees(hp15c_core::math::sci::pi())?.value;
/// assert_eq!(half_turn, Real::from(180_u8));
/// # Ok::<(), hp15c_core::Error>(())
/// ```
pub fn to_degrees(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().to_degrees())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(neg: bool, mag: u64, exp10: i32) -> Real {
        Real::from_scaled(neg, mag, exp10)
    }

    #[test]
    fn hours_to_hms_and_back() {
        assert_eq!(
            to_hms(r(false, 12345, -4)).value.to_string(),
            "1.140420000E0"
        );
        assert_eq!(
            to_hours(r(false, 114042, -5)).value.to_string(),
            "1.234500000E0"
        );
        assert_eq!(
            to_hms(r(true, 12345, -4)).value.to_string(),
            "-1.140420000E0"
        );
        assert_eq!(
            to_hours(r(true, 114042, -5)).value.to_string(),
            "-1.234500000E0"
        );
        assert_eq!(to_hms(r(false, 15, -1)).value, r(false, 130, -2));
        assert_eq!(to_hms(r(false, 5, 0)).value, r(false, 5, 0));
        // 0.5 h = 30 min; 0.001 h = 3.6 s.
        assert_eq!(to_hms(r(false, 5, -1)).value, r(false, 3, -1));
        assert_eq!(to_hms(r(false, 1, -3)).value, r(false, 36, -5));
        assert_eq!(to_hours(r(false, 36, -5)).value, r(false, 1, -3));
        // Tiny values.
        assert_eq!(to_hms(r(false, 1, -30)).value, r(false, 36, -32));
        assert_eq!(to_hours(r(false, 36, -32)).value, r(false, 1, -30));
    }

    /// Measured on an original HP-15C in FIX 9 (issue 13).
    #[test]
    fn hms_matches_the_hardware_in_the_last_digit() {
        for (input, expected) in [
            (1_999_999_999, "1.595999999E0"),
            (1_000_000_001, "1.000000001E0"),
            (1_000_000_002, "1.000000001E0"),
            (1_000_000_007, "1.000000002E0"),
            (7_250_000_018, "7.150000007E0"),
        ] {
            let x = r(false, input, -9);
            let result = to_hms(x);
            assert_eq!(result.value.to_string(), expected, "{input}");
            assert!(!result.overflow);
            // The sign is applied to the whole value (−1.5 gives −1.3 on an original HP-15C).
            let negative = to_hms(-x);
            assert_eq!(negative.value, -result.value, "-{input}");
        }
        // The inverse is exact and rounded once, as measured on the same calculator.
        assert_eq!(
            to_hours(r(false, 1_000_000_004, -9)).value.to_string(),
            "1.000000011E0"
        );
        assert_eq!(
            to_hours(r(false, 1_000_000_002, -9)).value.to_string(),
            "1.000000006E0"
        );
    }

    #[test]
    fn polar_and_rectangular() {
        let deg = AngleMode::Deg;
        let (rad, theta) = to_polar(r(false, 3, 0), r(false, 4, 0), deg).unwrap().value;
        assert_eq!(rad, r(false, 5, 0));
        assert_eq!(theta.to_string(), "5.313010235E1");
        let rect = to_rect(r(false, 1, 0), r(false, 90, 0), deg).unwrap();
        assert_eq!(rect.value, (Real::ZERO, r(false, 1, 0)));
        assert!(!rect.overflow);
        let polar = to_polar(r(true, 1, 0), Real::ZERO, deg).unwrap();
        assert_eq!(polar.value, (r(false, 1, 0), r(false, 180, 0)));
        // √2 × 9E99 is past the largest number: r clamps and the pair reports it.
        let big = r(false, 9, 99);
        let polar = to_polar(big, big, deg).unwrap();
        assert!(polar.overflow);
        assert_eq!(polar.value, (r(false, 9_999_999_999, 90), r(false, 45, 0)));
    }
}
