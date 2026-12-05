//! Coordinate, time and angle-unit conversions.

use super::sci::{from_radians, sin_cos};
use crate::error::Error;
use crate::number::{Arith, Real};
use crate::op::AngleMode;

/// Largest number of decimals for which the H.MS conversions use exact 128-bit
/// integers. Smaller values go through a single `Real` multiplication or division.
const EXACT_DECIMALS: i32 = 20;

/// Converts rectangular `(x, y)` to polar `(r, θ)`, with θ in `mode` units.
///
/// θ lies in (−180°, 180°].
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_polar(x: Real, y: Real, mode: AngleMode) -> Result<(Arith, Arith), Error> {
    let (xf, yf) = (x.to_f64(), y.to_f64());
    let r = Real::from_f64(xf.hypot(yf))?;
    let theta = from_radians(yf.atan2(xf), mode)?;
    Ok((r, theta))
}

/// Converts polar `(r, θ)`, with θ in `mode` units, to rectangular `(x, y)`.
///
/// Right angles are exact: `r = 1`, `θ = 90°` gives `x = 0`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_rect(r: Real, theta: Real, mode: AngleMode) -> Result<(Arith, Arith), Error> {
    let (s, c) = sin_cos(theta, mode);
    let rf = r.to_f64();
    Ok((Real::from_f64(rf * c)?, Real::from_f64(rf * s)?))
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
fn scaled(x: Real, num: u64, den: u64) -> Arith {
    let product = x.times(Real::from_scaled(false, num, 0));
    match product.value.divided_by(Real::from_scaled(false, den, 0)) {
        Ok(q) => Arith {
            value: q.value,
            overflow: product.overflow || q.overflow,
        },
        Err(_) => product,
    }
}

/// Converts decimal hours to H.MMSSss (hours, minutes, seconds with decimals).
///
/// `1.2345` gives `1.140420`. The sign applies to the whole value. The digits are exact
/// before rounding to 10 digits, so seconds that round up to 60 are not carried into
/// the minutes.
pub fn to_hms(x: Real) -> Arith {
    if x.is_integer() {
        return Arith {
            value: x,
            overflow: false,
        };
    }
    let Some((decimals, hours, fraction)) = split(x) else {
        // Below 1E-11 there are no hours or minutes and the seconds are 3600·x, so
        // H.MMSSss is 36·x/100.
        return scaled(x, 36, 100);
    };
    let scale = 10u128.pow(decimals);
    // Seconds past the hour, scaled by 10^decimals.
    let seconds = fraction * 3600;
    let minutes = seconds / (60 * scale);
    let rest = seconds - minutes * 60 * scale;
    // hours + minutes/100 + rest/(10^4 · scale) over a common scale of 10^(decimals + 4).
    let total = hours * scale * 10_000 + minutes * scale * 100 + rest;
    let exp10 = -(i32::try_from(decimals).unwrap_or(0) + 4);
    Real::from_wide(x.is_negative(), total, exp10)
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
    let exp10 = -(i32::try_from(decimals).unwrap_or(0) + 12);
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
        // Tiny values take the single-rounding path.
        assert_eq!(to_hms(r(false, 1, -30)).value, r(false, 36, -32));
        assert_eq!(to_hours(r(false, 36, -32)).value, r(false, 1, -30));
    }

    #[test]
    fn polar_and_rectangular() {
        let deg = AngleMode::Deg;
        let (rad, theta) = to_polar(r(false, 3, 0), r(false, 4, 0), deg).unwrap();
        assert_eq!(rad.value, r(false, 5, 0));
        assert_eq!(theta.value.to_string(), "5.313010235E1");
        let (x, y) = to_rect(r(false, 1, 0), r(false, 90, 0), deg).unwrap();
        assert_eq!((x.value, y.value), (Real::ZERO, r(false, 1, 0)));
        let (rad, theta) = to_polar(r(true, 1, 0), Real::ZERO, deg).unwrap();
        assert_eq!((rad.value, theta.value), (r(false, 1, 0), r(false, 180, 0)));
    }
}
