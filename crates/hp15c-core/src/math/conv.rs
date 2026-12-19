//! Coordinate, time and angle-unit conversions.

use super::sci::{from_radians, sin_cos};
use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use crate::op::AngleMode;

/// Largest number of decimals for which the H.MS conversions use exact 128-bit
/// integers. Smaller values go through a single `Real` multiplication or division.
const EXACT_DECIMALS: i32 = 20;

/// Two rounded results as a pair, keeping the overflow of either.
fn pair(a: Arith, b: Arith) -> Arith<(Real, Real)> {
    Arith {
        value: (a.value, b.value),
        overflow: a.overflow || b.overflow,
    }
}

/// Converts rectangular `(x, y)` to polar `(r, θ)`, with θ in `mode` units.
///
/// θ lies in (−180°, 180°].
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_polar(x: Real, y: Real, mode: AngleMode) -> Result<Arith<(Real, Real)>, Error> {
    let (xf, yf) = (x.to_f64(), y.to_f64());
    let r = Real::from_f64(xf.hypot(yf))?;
    let theta = from_radians(yf.atan2(xf), mode)?;
    Ok(pair(r, theta))
}

/// Converts polar `(r, θ)`, with θ in `mode` units, to rectangular `(x, y)`.
///
/// Right angles are exact: `r = 1`, `θ = 90°` gives `x = 0`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_rect(r: Real, theta: Real, mode: AngleMode) -> Result<Arith<(Real, Real)>, Error> {
    let (s, c) = sin_cos(theta, mode);
    let rf = r.to_f64();
    Ok(pair(Real::from_f64(rf * c)?, Real::from_f64(rf * s)?))
}

/// Splits `|x|` into `(decimals, whole, fraction)` with
/// `|x| = whole + fraction / 10^decimals`. Returns `None` if `x` has no fractional part
/// or too many decimals for exact work.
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

/// Multiplies `x` by `num / den`, rounding once.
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

/// One pass of the hours-to-minutes conversion: `int(v) + 0.6 × frac(v)`, with the
/// product and the sum each rounded to 10 digits. `overflow` is set if either overflows.
fn hms_step(v: Real) -> Arith {
    let scaled = v.fract().times(Real::from_scaled(false, 6, -1));
    let sum = v.trunc().plus(scaled.value);
    Arith {
        value: sum.value,
        overflow: scaled.overflow || sum.overflow,
    }
}

/// Converts decimal hours to H.MMSSss (hours, minutes, seconds with decimals).
///
/// `1.2345` gives `1.140420`. The conversion runs on `|x|` and the sign is restored.
///
/// The calculator rounds to 10 digits after each step, so the last digit can differ
/// from the exactly rounded result, and 59 minutes 60 seconds never appears:
/// `1.999999999` gives `1.595999999`. This follows a model fitted to five measurements
/// on an original HP-15C (issue 13), with every operation rounded to 10 digits:
///
/// ```text
/// step(v) = int(v) + 0.6 × frac(v)
/// result  = step(step(|x|) × 100) ÷ 100
/// ```
///
/// The first step turns the fraction of an hour into minutes and the second turns the
/// fraction of a minute into seconds. It is not the calculator's actual routine. The
/// five measurements were all positive values above 1 with at most ten digits; an
/// original HP-15C also gives −1.3, 0.3 and 1E15 for −1.5, 0.5 and 1E15 (2026-12-09),
/// which covers negative `x`, `|x|` below 1 and `|x|` so large that `step(|x|) × 100`
/// needs more than 10 digits.
pub fn to_hms(x: Real) -> Arith {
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

/// Converts H.MMSSss to decimal hours. The inverse of [`to_hms`].
///
/// `1.140420` gives `1.2345`. The sign applies to the whole value. Minutes and seconds
/// are not checked to be below 60.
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

/// Converts degrees to radians.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn to_radians(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().to_radians())
}

/// Converts radians to degrees.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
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
