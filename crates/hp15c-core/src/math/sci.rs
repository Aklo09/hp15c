//! Powers, logarithms, trigonometric and hyperbolic functions, and percentages.
//!
//! Functions built from `+ − × ÷ √` use [`Real`]'s exact arithmetic. The transcendental
//! functions compute in `f64` and round to 10 digits; a result that is not finite or is
//! above `9.999999999E99` clamps with `overflow` set. These functions take plain values,
//! not a calculator, so other code can call them directly.
//!
//! [`sin`], [`cos`] and [`tan`] reduce the angle exactly first: to its quadrant in DEG and
//! GRAD, so multiples of a right angle give exact results, and by multiples of π/2 (held
//! to 29 decimals) in RAD. A RAD angle of 10^8 or more is not reduced this way, and its
//! last digits can be wrong.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use crate::op::AngleMode;
use std::f64::consts::PI;

fn exact(value: Real) -> Arith {
    Arith {
        value,
        overflow: false,
    }
}

/// π as the calculator holds it: `3.141592654`.
pub fn pi() -> Real {
    Real::from_scaled(false, 3_141_592_654, -9)
}

/// `x²`.
pub fn square(x: Real) -> Arith {
    x.times(x)
}

/// `√x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is negative.
pub fn sqrt(x: Real) -> Result<Arith, Error> {
    x.sqrt().map(exact)
}

/// `1/x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero.
pub fn reciprocal(x: Real) -> Result<Arith, Error> {
    Real::ONE.divided_by(x)
}

/// `eˣ`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn exp(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().exp())
}

/// The natural logarithm.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero or negative.
pub fn ln(x: Real) -> Result<Arith, Error> {
    if x.is_zero() || x.is_negative() {
        return Err(Error::ImproperMath);
    }
    Real::from_f64(ln_f64(x))
}

/// `ln x` in `f64` for a positive `x`.
///
/// Near 1 the offset `x − 1` is exact in `Real` and `ln_1p` keeps the digits that
/// converting `x` to `f64` would lose.
fn ln_f64(x: Real) -> f64 {
    match near_one(x) {
        Some(offset) => offset.to_f64().ln_1p(),
        None => x.to_f64().ln(),
    }
}

/// `x − 1` when `x` lies in [0.5, 1.5], where the subtraction is exact in `Real`.
fn near_one(x: Real) -> Option<Real> {
    let offset = x.minus(Real::ONE).value;
    (offset.abs() <= Real::from_scaled(false, 5, -1)).then_some(offset)
}

/// `10ˣ`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn exp10(x: Real) -> Result<Arith, Error> {
    Real::from_f64(10f64.powf(x.to_f64()))
}

/// The base-10 logarithm.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is zero or negative.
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
    x.to_integer().is_some_and(|n| n % 2 == 1)
}

/// `yˣ`.
///
/// A negative `y` with an integer `x` gives the signed result: odd `x` is negative.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `y` is zero and `x` is not positive, or if `y` is
/// negative and `x` is not an integer.
pub fn power(y: Real, x: Real) -> Result<Arith, Error> {
    if y.is_zero() {
        return if x.is_zero() || x.is_negative() {
            Err(Error::ImproperMath)
        } else {
            Ok(exact(Real::ZERO))
        };
    }
    if y.is_negative() && !x.is_integer() {
        return Err(Error::ImproperMath);
    }
    let base = y.abs();
    let xf = x.to_f64();
    // Near 1 the offset `y − 1` is exact, which keeps ln(y) accurate for large `x`.
    let offset = base.minus(Real::ONE).value;
    let magnitude = if offset.abs() < Real::from_scaled(false, 25, -2) {
        (xf * offset.to_f64().ln_1p()).exp()
    } else {
        base.to_f64().powf(xf)
    };
    let negative = y.is_negative() && is_odd_integer(x);
    Real::from_f64(if negative { -magnitude } else { magnitude })
}

/// `%`: `y × x / 100`, rounded once.
///
/// The product is formed exactly, so `y = 1E99`, `x = 100` gives `1E99` without an
/// intermediate overflow.
pub fn percent(y: Real, x: Real) -> Arith {
    if y.is_zero() || x.is_zero() {
        return exact(Real::ZERO);
    }
    let magnitude = u128::from(y.mantissa()) * u128::from(x.mantissa());
    // Each mantissa is scaled by 10^9; dividing by 100 lowers the exponent by 2.
    let exp10 = i32::from(y.exponent()) + i32::from(x.exponent()) - 18 - 2;
    Real::from_wide(y.is_negative() != x.is_negative(), magnitude, exp10)
}

/// `Δ%`: `100 × (x − y) / y`.
///
/// The quotient `(x − y) / y` is rounded first and then scaled by 100, which only shifts
/// the exponent, so a result that fits never overflows on the way.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `y` is zero.
pub fn percent_change(y: Real, x: Real) -> Result<Arith, Error> {
    let diff = x.minus(y);
    let q = if diff.overflow {
        // x − y does not fit (X and Y are large with opposite signs): use x/y − 1.
        let ratio = x.divided_by(y)?;
        let q = ratio.value.minus(Real::ONE);
        Arith {
            value: q.value,
            overflow: ratio.overflow || q.overflow,
        }
    } else {
        diff.value.divided_by(y)?
    };
    let scaled = q.value.times(Real::from(100_u8));
    Ok(Arith {
        value: scaled.value,
        overflow: q.overflow || scaled.overflow,
    })
}

/// The angle units per full turn and per quadrant, or `None` for radians.
fn turn(mode: AngleMode) -> Option<(u64, u64)> {
    match mode {
        AngleMode::Deg => Some((360, 90)),
        AngleMode::Grad => Some((400, 100)),
        AngleMode::Rad => None,
    }
}

/// `|x|` modulo `period`, computed exactly in decimal. `x` must not be negative.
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
        return Real::from_scaled(false, u64::try_from(r).or_invariant(0), 0);
    }
    let decimals = 9 - e;
    if decimals >= 8 {
        // Below 100, so already reduced.
        return x;
    }
    let modulus = period * 10u128.pow(u32::try_from(decimals).or_invariant(0));
    Real::from_scaled(false, u64::try_from(m % modulus).or_invariant(0), -decimals)
}

/// The sine and cosine of `x` in the given angle mode, as `f64`.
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
                let (s, c) = rotate(quadrant, r.sin(), r.cos());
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
    let step = Real::from_scaled(false, quarter, 0);
    let flipped = rem > Real::from_scaled(false, quarter / 2, 0);
    let rem = if flipped { step.minus(rem).value } else { rem };
    let (s0, c0) = if rem.is_zero() {
        if flipped { (1.0, 0.0) } else { (0.0, 1.0) }
    } else {
        let units = rem.to_f64();
        let radians = if period == 360 {
            units.to_radians()
        } else {
            units * (PI / 200.0)
        };
        let (s, c) = radians.sin_cos();
        if flipped { (c, s) } else { (s, c) }
    };
    let (s, c) = rotate(quadrant, s0, c0);
    (if x.is_negative() { -s } else { s }, c)
}

/// The sine and cosine of `quadrant × 90° + a`, given those of `a`.
fn rotate(quadrant: u128, s0: f64, c0: f64) -> (f64, f64) {
    match quadrant % 4 {
        0 => (s0, c0),
        1 => (c0, -s0),
        2 => (-s0, -c0),
        _ => (-c0, s0),
    }
}

/// π/2 to 29 decimals, as an integer: 1.57079632679489661923132169164.
const HALF_PI_E29: u128 = 157_079_632_679_489_661_923_132_169_164;

/// Largest radian argument reduced with 128-bit arithmetic: `x × 10^29` must fit in
/// `u128`. Larger arguments use the plain `f64` sine and cosine.
const RADIAN_REDUCTION_LIMIT: u64 = 100_000_000;

/// Reduces a radian angle `x ≥ 1` below [`RADIAN_REDUCTION_LIMIT`] to `x = k·π/2 + r`
/// with |r| ≤ π/4, returning `k` and `r` as `f64`.
///
/// The subtraction is exact decimal arithmetic with π/2 held to 29 decimals, so the
/// digits of `x` that `f64` cannot hold are not lost near a multiple of π/2. Returns
/// `None` for `x < 1` (no reduction needed) and for `x ≥ 10^8`.
fn reduce_radians(x: Real) -> Option<(u128, f64)> {
    if x < Real::ONE || x >= Real::from_scaled(false, RADIAN_REDUCTION_LIMIT, 0) {
        return None;
    }
    // x = mantissa × 10^(e − 9), so x × 10^29 = mantissa × 10^(e + 20), at most 10^37.
    let shift = u32::try_from(i32::from(x.exponent()) + 20).ok()?;
    let scaled = u128::from(x.mantissa()).checked_mul(10u128.checked_pow(shift)?)?;
    let k = (scaled + HALF_PI_E29 / 2) / HALF_PI_E29;
    let product = k * HALF_PI_E29;
    let (negative, magnitude) = if scaled >= product {
        (false, scaled - product)
    } else {
        (true, product - scaled)
    };
    let r: f64 = format!("{magnitude}e-29").parse().ok()?;
    Some((k, if negative { -r } else { r }))
}

/// Splits `x` (not negative) into a quadrant number 0 to 3 and the remainder within it.
fn fold(x: Real, period: u64, quarter: u64) -> (u128, Real) {
    let mut rem = reduce(x, period);
    let step = Real::from_scaled(false, quarter, 0);
    let mut quadrant = 0;
    while quadrant < 3 && rem >= step {
        rem = rem.minus(step).value;
        quadrant += 1;
    }
    (quadrant, rem)
}

/// `sin x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::sci::sin;
/// use hp15c_core::Real;
/// use hp15c_core::AngleMode;
///
/// // In DEG the sine of 180 is exactly zero and the sine of 30 exactly one half.
/// let sin_of = |degrees| sin(Real::from_scaled(false, degrees, 0), AngleMode::Deg).unwrap().value;
/// assert_eq!(sin_of(180), Real::ZERO);
/// assert_eq!(sin_of(30), Real::from_scaled(false, 5, -1));
/// ```
pub fn sin(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    Real::from_f64(sin_cos(x, mode).0)
}

/// `cos x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn cos(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    Real::from_f64(sin_cos(x, mode).1)
}

/// `tan x`.
///
/// In DEG and GRAD at an odd multiple of a quadrant (90°, 270°, 100 grad), where the
/// cosine is exactly zero, the result is `+9.999999999E99` with `overflow` set, whatever
/// the sign of the angle. Measured on an original HP-15C at 90° and −90° (issue 14);
/// 270°, −270° and the GRAD poles are *unverified*. In RAD no angle is special: the
/// tangent is sin/cos after the reduction described in the [module docs](self).
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn tan(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    let (s, c) = sin_cos(x, mode);
    if mode != AngleMode::Rad && c == 0.0 {
        return Real::from_f64(f64::INFINITY);
    }
    Real::from_f64(s / c)
}

/// Converts an angle in radians to the units of `mode` and rounds it.
pub(crate) fn from_radians(radians: f64, mode: AngleMode) -> Result<Arith, Error> {
    Real::from_f64(match mode {
        AngleMode::Rad => radians,
        AngleMode::Deg => radians.to_degrees(),
        AngleMode::Grad => radians * (200.0 / PI),
    })
}

/// `cos⁻¹ |x|` in radians for `|x| ≤ 1`.
///
/// Near 1 the distance `1 − |x|` is exact in `Real`, and `cos⁻¹(1 − d) = 2 sin⁻¹(√(d/2))`
/// keeps the digits that converting `x` to `f64` would lose.
fn acos_abs(x: Real) -> f64 {
    let d = Real::ONE.minus(x.abs()).value;
    if d <= Real::from_scaled(false, 5, -1) {
        2.0 * (d.to_f64() / 2.0).sqrt().asin()
    } else {
        x.abs().to_f64().acos()
    }
}

/// `sin⁻¹ x`, as an angle in `mode`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| > 1`.
pub fn asin(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    if x.abs() > Real::ONE {
        return Err(Error::ImproperMath);
    }
    let magnitude = if x.abs() >= Real::from_scaled(false, 5, -1) {
        std::f64::consts::FRAC_PI_2 - acos_abs(x)
    } else {
        x.abs().to_f64().asin()
    };
    from_radians(
        if x.is_negative() {
            -magnitude
        } else {
            magnitude
        },
        mode,
    )
}

/// `cos⁻¹ x`, as an angle in `mode`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| > 1`.
pub fn acos(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    if x.abs() > Real::ONE {
        return Err(Error::ImproperMath);
    }
    let magnitude = acos_abs(x);
    from_radians(
        if x.is_negative() {
            PI - magnitude
        } else {
            magnitude
        },
        mode,
    )
}

/// `tan⁻¹ x`, as an angle in `mode`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn atan(x: Real, mode: AngleMode) -> Result<Arith, Error> {
    from_radians(x.to_f64().atan(), mode)
}

/// `sinh x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn sinh(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().sinh())
}

/// `cosh x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn cosh(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().cosh())
}

/// `tanh x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn tanh(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().tanh())
}

/// `sinh⁻¹ x`.
///
/// # Errors
///
/// Never fails for a valid `Real`; the `Result` keeps the signature uniform.
pub fn asinh(x: Real) -> Result<Arith, Error> {
    Real::from_f64(x.to_f64().asinh())
}

/// `cosh⁻¹ x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x < 1`.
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

/// `tanh⁻¹ x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `|x| ≥ 1`.
pub fn atanh(x: Real) -> Result<Arith, Error> {
    if x.abs() >= Real::ONE {
        return Err(Error::ImproperMath);
    }
    let d = Real::ONE.minus(x.abs()).value;
    let magnitude = if d <= Real::from_scaled(false, 5, -1) {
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

    fn r(neg: bool, mag: u64, exp10: i32) -> Real {
        Real::from_scaled(neg, mag, exp10)
    }

    fn n(v: u64) -> Real {
        r(false, v, 0)
    }

    #[test]
    fn exact_trig_values() {
        let deg = AngleMode::Deg;
        assert_eq!(sin(n(180), deg).unwrap().value, Real::ZERO);
        assert_eq!(sin(n(360), deg).unwrap().value, Real::ZERO);
        assert_eq!(sin(n(30), deg).unwrap().value, r(false, 5, -1));
        assert_eq!(cos(n(90), deg).unwrap().value, Real::ZERO);
        assert_eq!(cos(n(60), deg).unwrap().value, r(false, 5, -1));
        assert_eq!(sin(r(true, 90, 0), deg).unwrap().value, r(true, 1, 0));
        assert_eq!(cos(n(180), deg).unwrap().value, r(true, 1, 0));
        // Huge angles reduce exactly: 3.6E20 = 360 × 10^18.
        assert_eq!(sin(r(false, 36, 19), deg).unwrap().value, Real::ZERO);
        assert_eq!(sin(n(200), AngleMode::Grad).unwrap().value, Real::ZERO);
        assert_eq!(cos(n(100), AngleMode::Grad).unwrap().value, Real::ZERO);
        // Fractional angles reduce exactly as well.
        assert_eq!(
            sin(r(false, 1800000000, -7), deg).unwrap().value,
            Real::ZERO
        );
    }

    #[test]
    fn tangent_poles() {
        let t = tan(n(90), AngleMode::Deg).unwrap();
        assert!(t.overflow);
        assert_eq!(t.value.to_string(), "9.999999999E99");
        // Measured on an original HP-15C (issue 14): 90 CHS TAN overflows positive.
        let t = tan(r(true, 90, 0), AngleMode::Deg).unwrap();
        assert!(t.overflow && !t.value.is_negative());
        assert_eq!(t.value.to_string(), "9.999999999E99");
        // Unverified: the other poles follow the same rule.
        let t = tan(r(true, 270, 0), AngleMode::Deg).unwrap();
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(n(270), AngleMode::Deg).unwrap();
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(n(100), AngleMode::Grad).unwrap();
        assert!(t.overflow && !t.value.is_negative());
        let t = tan(r(true, 100, 0), AngleMode::Grad).unwrap();
        assert!(t.overflow && !t.value.is_negative());
        assert!(!tan(n(90), AngleMode::Rad).unwrap().overflow);
        assert_eq!(tan(n(45), AngleMode::Deg).unwrap().value, n(1));
        assert_eq!(tan(n(180), AngleMode::Deg).unwrap().value, Real::ZERO);
    }

    #[test]
    fn radians_are_not_special() {
        let s = sin(pi(), AngleMode::Rad).unwrap().value;
        assert_eq!(s.to_string(), "-4.102067615E-10");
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
        assert_eq!(atan(n(1), AngleMode::Grad).unwrap().value, n(50));
        assert_eq!(acos(n(2), AngleMode::Deg), Err(Error::ImproperMath));
        assert_eq!(acosh(r(false, 5, -1)), Err(Error::ImproperMath));
        assert_eq!(atanh(n(1)), Err(Error::ImproperMath));
        assert_eq!(acosh(n(1)).unwrap().value, Real::ZERO);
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
        assert_eq!(
            cos(almost_90, deg).unwrap().value.to_string(),
            "1.745329252E-9"
        );
        assert_eq!(
            sin(almost_180, deg).unwrap().value.to_string(),
            "1.745329252E-9"
        );
        assert_eq!(
            tan(almost_90, deg).unwrap().value.to_string(),
            "5.729577951E8"
        );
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
        assert_eq!(
            tan(half_pi, rad).unwrap().value.to_string(),
            "-4.875590038E9"
        );
        // Near the top of the reduced range and at the first unreduced value (10^8).
        // sin(99999999.99) and sin(1E8) were computed with 60-digit arithmetic.
        let inside = r(false, 9_999_999_999, -2);
        assert_eq!(
            sin(inside, rad).unwrap().value.to_string(),
            "9.352262359E-1"
        );
        assert_eq!(
            sin(-inside, rad).unwrap().value.to_string(),
            "-9.352262359E-1"
        );
        assert_eq!(
            sin(r(false, 1, 8), rad).unwrap().value.to_string(),
            "9.316390271E-1"
        );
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
