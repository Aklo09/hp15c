//! Complex arithmetic and functions, as the HP-15C computes them in Complex mode.
//!
//! Every function takes [`Complex`] values and returns the result with an overflow flag,
//! like the real functions in [`sci`]. The definitions and principal branches
//! are those of the *HP-15C Advanced Functions Handbook*, Section 3, pp. 59-62.
//!
//! - **Real numbers give real answers.** When every imaginary part is zero and the real
//!   function is defined for the arguments, the result is the real function's result with
//!   imaginary part zero. So `2³` is exactly `8` and a polynomial of a real number stays
//!   real. A real argument outside the real function's domain gives the complex value:
//!   `√−5` is `0 + 2.236067977i`.
//! - **Angles are radians.** The trigonometric functions and their inverses ignore the
//!   angle mode (p. 58). Only [`to_polar`] and [`to_rect`] use it.
//! - **Branch cuts** are drawn on a calculator without a signed zero, so each function's
//!   docs say which side of its cut the cut itself belongs to: the cut takes the values of
//!   the side it is continuous with.
//! - **Rounding and accuracy.** `+`, `−` and `×` are exact for each component and rounded
//!   once. Division and the functions compute in `f64`, from sums and products formed
//!   exactly where a cancellation could lose digits, and round each component once to 10
//!   digits. The complex relative error is about 5×10⁻¹⁰ at most, which is the final
//!   rounding itself and inside the Handbook's `6×10⁻¹⁰` (p. 64). A component much smaller
//!   than the other is as accurate as its size allows. Exceptions:
//!   - Radian angles of 10⁸ and above use plain `f64` trigonometry, as the real functions
//!     do, so the error grows with the angle (about 10⁻⁸ at 10⁸ and more beyond).
//!   - `yˣ` with a general `y` (neither real-negative nor pure imaginary) forms the angle
//!     Im(x LN y) in `f64`: about 8×10⁻¹⁰ at 10⁷ and 2.4×10⁻⁹ at 10⁸ for `2^(iy)`.
//!     10ˣ, eˣ and `yˣ` with `y` real-negative or pure imaginary and `x` real reduce the
//!     angle exactly and keep the 5×10⁻¹⁰ bound up to 10⁸.
//!   - A component below `1E-99` becomes 0, so a result near the bottom of the range can
//!     lose its smaller component.
//! - **Overflow.** An intermediate `f64` value can overflow to infinity (`e^1000`); the
//!   component is then clamped to ±9.999999999E99 and `overflow` is set. Zero factors
//!   are handled so that `0 × ∞` is 0, not NaN.

use super::conv;
use super::sci;
use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use crate::op::{AngleMode, ArithOp, DyadicFn, MonadicFn};
use std::f64::consts::{FRAC_PI_2, LN_10, PI};

/// A complex number `re + i·im` of two [`Real`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Complex {
    /// The real part.
    pub re: Real,
    /// The imaginary part.
    pub im: Real,
}

impl Complex {
    /// Zero.
    pub const ZERO: Complex = Complex {
        re: Real::ZERO,
        im: Real::ZERO,
    };

    /// `re + i·im`.
    pub fn new(re: Real, im: Real) -> Complex {
        Complex { re, im }
    }

    /// A real number: `re + 0i`.
    pub fn real(re: Real) -> Complex {
        Complex { re, im: Real::ZERO }
    }

    /// `true` if both parts are zero.
    pub fn is_zero(self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    /// `true` if the imaginary part is zero.
    pub fn is_real(self) -> bool {
        self.im.is_zero()
    }
}

/// The result of a complex function: a [`Complex`] with the overflow flag of its parts.
pub type ComplexResult = Result<Arith<Complex>, Error>;

/// Combines two rounded components, keeping the overflow of either.
fn pair(re: Arith, im: Arith) -> Arith<Complex> {
    Arith {
        value: Complex {
            re: re.value,
            im: im.value,
        },
        overflow: re.overflow || im.overflow,
    }
}

/// Rounds two `f64` components to 10 digits each.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] for a NaN, which no valid input produces.
fn finish(re: f64, im: f64) -> ComplexResult {
    Ok(pair(Real::from_f64(re)?, Real::from_f64(im)?))
}

/// The real result `r` as a complex number with imaginary part zero.
fn from_real(r: Arith) -> Arith<Complex> {
    Arith {
        value: Complex::real(r.value),
        overflow: r.overflow,
    }
}

/// The real function's answer when `z` is real and the function is defined there.
fn real_answer(z: Complex, f: impl FnOnce(Real) -> Result<Arith, Error>) -> Option<Arith<Complex>> {
    if z.is_real() {
        f(z.re).ok().map(from_real)
    } else {
        None
    }
}

/// `a × b` for `f64`s, with zero when either is zero even if the other is infinite.
fn mul_f(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

/// `(a + bi)(c + di)` in `f64`.
fn mul_c((a, b): (f64, f64), (c, d): (f64, f64)) -> (f64, f64) {
    (a * c - b * d, a * d + b * c)
}

/// `x − 1` for `x ≥ 0`. Exact in `Real` for `x` from 0.5 to 1.5, where converting `x`
/// to `f64` first would lose the digits that matter near 1.
fn minus_one(x: Real) -> f64 {
    let (low, high) = (
        Real::from_scaled(false, 5, -1),
        Real::from_scaled(false, 15, -1),
    );
    if x >= low && x <= high {
        x.minus(Real::ONE).value.to_f64()
    } else {
        x.to_f64() - 1.0
    }
}

/// `|z|² − 1` for `z = x + iy` whose larger component lies in [0.5, 1.5], or `None`.
///
/// With `d = |big| − 1` exact in `Real`, `|z|² − 1 = d² + 2d + small²`. The squares are
/// summed exactly, so the result is exactly `0` for `0.6 + 0.8i` and keeps its digits
/// when `|z|` is within a few ulps of 1.
fn excess_over_one(x: Real, y: Real) -> Option<f64> {
    let (big, small) = if x.abs() >= y.abs() {
        (x.abs(), y.abs())
    } else {
        (y.abs(), x.abs())
    };
    let (low, high) = (
        Real::from_scaled(false, 5, -1),
        Real::from_scaled(false, 15, -1),
    );
    if big < low || big > high {
        return None;
    }
    let d = big.minus(Real::ONE).value;
    Some(Real::sum_of_products_f64(d, d, small, small) + 2.0 * d.to_f64())
}

/// `ln |x + iy|`, accurate near `|z| = 1` through [`excess_over_one`] and `ln_1p`.
fn ln_abs(x: Real, y: Real) -> f64 {
    match excess_over_one(x, y) {
        Some(excess) => 0.5 * excess.ln_1p(),
        None => x.to_f64().hypot(y.to_f64()).ln(),
    }
}

/// `z + w`.
pub fn add(z: Complex, w: Complex) -> Arith<Complex> {
    pair(z.re.plus(w.re), z.im.plus(w.im))
}

/// `z − w`.
pub fn sub(z: Complex, w: Complex) -> Arith<Complex> {
    pair(z.re.minus(w.re), z.im.minus(w.im))
}

/// `z × w`: `(ac − bd) + i(ad + bc)`, each part formed exactly and rounded once.
pub fn mul(z: Complex, w: Complex) -> Arith<Complex> {
    pair(
        Real::sum_of_products(z.re, w.re, z.im.negated(), w.im),
        Real::sum_of_products(z.re, w.im, z.im, w.re),
    )
}

/// `z ÷ w`.
///
/// A real or purely imaginary `w` divides each part of `z` by a `Real`, so the parts are
/// rounded exactly as real division rounds. Otherwise the numerator and `|w|²` are formed
/// exactly and divided in `f64`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `w` is zero.
pub fn div(z: Complex, w: Complex) -> ComplexResult {
    if w.is_zero() {
        return Err(Error::ImproperMath);
    }
    if w.im.is_zero() {
        return Ok(pair(z.re.divided_by(w.re)?, z.im.divided_by(w.re)?));
    }
    if w.re.is_zero() {
        // (a + bi) ÷ di = b/d − (a/d)i.
        let im = z.re.divided_by(w.im)?;
        return Ok(pair(
            z.im.divided_by(w.im)?,
            Arith {
                value: im.value.negated(),
                overflow: im.overflow,
            },
        ));
    }
    let den = Real::sum_of_products_f64(w.re, w.re, w.im, w.im);
    let re = Real::sum_of_products_f64(z.re, w.re, z.im, w.im);
    let im = Real::sum_of_products_f64(z.im, w.re, z.re.negated(), w.im);
    finish(re / den, im / den)
}

/// Applies a four-function operation to `y` and `x`: `y + x`, `y − x`, `y × x` or `y ÷ x`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] for a division by zero.
pub fn arith(op: ArithOp, y: Complex, x: Complex) -> ComplexResult {
    match op {
        ArithOp::Add => Ok(add(y, x)),
        ArithOp::Sub => Ok(sub(y, x)),
        ArithOp::Mul => Ok(mul(y, x)),
        ArithOp::Div => div(y, x),
    }
}

/// `z²`, each part exact and rounded once.
pub fn square(z: Complex) -> Arith<Complex> {
    pair(
        Real::sum_of_products(z.re, z.re, z.im.negated(), z.im),
        Real::sum_of_products(z.re, z.im, z.re, z.im),
    )
}

/// `|z|`, with imaginary part zero.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn abs(z: Complex) -> ComplexResult {
    if z.is_real() {
        return Ok(from_real(Arith {
            value: z.re.abs(),
            overflow: false,
        }));
    }
    finish(z.re.to_f64().hypot(z.im.to_f64()), 0.0)
}

/// `1/z = x/|z|² − i·y/|z|²`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `z` is zero.
pub fn reciprocal(z: Complex) -> ComplexResult {
    if z.is_zero() {
        return Err(Error::ImproperMath);
    }
    if let Some(r) = real_answer(z, sci::reciprocal) {
        return Ok(r);
    }
    if z.re.is_zero() {
        let q = Real::ONE.divided_by(z.im)?;
        return Ok(pair(
            Arith {
                value: Real::ZERO,
                overflow: false,
            },
            Arith {
                value: q.value.negated(),
                overflow: q.overflow,
            },
        ));
    }
    let den = Real::sum_of_products_f64(z.re, z.re, z.im, z.im);
    finish(z.re.to_f64() / den, -z.im.to_f64() / den)
}

/// The principal square root, with `−π < θ ≤ π`.
///
/// The cut is the negative real axis, and it belongs to the upper half-plane: `√−5` is
/// `+2.236067977i` (Advanced Functions Handbook p. 60).
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn sqrt(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::sqrt) {
        return Ok(r);
    }
    if z.is_real() {
        // A negative real number: the cut, which takes the upper side.
        let root = sci::sqrt(z.re.abs())?;
        return Ok(Arith {
            value: Complex::new(Real::ZERO, root.value),
            overflow: root.overflow,
        });
    }
    let (x, y) = (z.re.to_f64(), z.im.to_f64());
    let r = x.hypot(y);
    if x >= 0.0 {
        let t = ((r + x) / 2.0).sqrt();
        finish(t, y / (2.0 * t))
    } else {
        let t = ((r - x) / 2.0).sqrt();
        finish(y.abs() / (2.0 * t), t.copysign(y))
    }
}

/// The principal natural logarithm: `ln|z| + iθ` with `−π < θ ≤ π`.
///
/// The cut is the negative real axis, and it belongs to the upper half-plane: `LN(−1)` is
/// `iπ` (p. 60).
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `z` is zero.
pub fn ln(z: Complex) -> ComplexResult {
    if z.is_zero() {
        return Err(Error::ImproperMath);
    }
    if let Some(r) = real_answer(z, sci::ln) {
        return Ok(r);
    }
    finish(ln_abs(z.re, z.im), z.im.to_f64().atan2(z.re.to_f64()))
}

/// `LOG(z) = LN(z) / LN(10)` (p. 62), with the cut of [`ln`].
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `z` is zero.
pub fn log10(z: Complex) -> ComplexResult {
    if z.is_zero() {
        return Err(Error::ImproperMath);
    }
    if let Some(r) = real_answer(z, sci::log10) {
        return Ok(r);
    }
    finish(
        ln_abs(z.re, z.im) / LN_10,
        z.im.to_f64().atan2(z.re.to_f64()) / LN_10,
    )
}

/// `eᶻ = eˣ(cos y + i sin y)`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn exp(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::exp) {
        return Ok(r);
    }
    let (s, c) = sci::sin_cos(z.im, AngleMode::Rad);
    let e = z.re.to_f64().exp();
    finish(mul_f(e, c), mul_f(e, s))
}

/// `10ᶻ = e^(z ln 10)`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn exp10(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::exp10) {
        return Ok(r);
    }
    let (s, c) = sin_cos_ln10(z.im);
    let e = 10f64.powf(z.re.to_f64());
    finish(mul_f(e, c), mul_f(e, s))
}

/// `e^(p + iq)` for `f64` parts, with zero for a zero trigonometric factor.
fn exp_f64(p: f64, q: f64) -> (f64, f64) {
    let e = p.exp();
    let (s, c) = q.sin_cos();
    (mul_f(e, c), mul_f(e, s))
}

/// The largest integer exponent that `yˣ` computes by repeated multiplication.
const MAX_INTEGER_POWER: u64 = 1024;

/// `z^n` for an integer `n`, by repeated squaring in `f64`.
///
/// Returns `None` if the result is not finite or a negative power would divide by zero,
/// so that the caller can use the logarithm instead.
fn integer_power(z: Complex, n: u64, negative: bool) -> Option<(f64, f64)> {
    let mut base = (z.re.to_f64(), z.im.to_f64());
    let mut result = (1.0, 0.0);
    let mut k = n;
    while k > 0 {
        if k & 1 == 1 {
            result = mul_c(result, base);
        }
        k >>= 1;
        if k > 0 {
            base = mul_c(base, base);
        }
    }
    if !(result.0.is_finite() && result.1.is_finite()) {
        return None;
    }
    if !negative {
        return Some(result);
    }
    let den = result.0 * result.0 + result.1 * result.1;
    (den.is_finite() && den > 0.0).then(|| (result.0 / den, -result.1 / den))
}

/// Rotates the sine and cosine `(s, c)` of an angle `a` into those of `quadrant·π/2 + a`.
fn rotate_quadrants(quadrant: u128, (s, c): (f64, f64)) -> (f64, f64) {
    match quadrant % 4 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// The sine and cosine of `x·k·π/2` for a `Real` `x` and `k` of 1 or 2.
///
/// `x·k` is reduced exactly in decimal to a quadrant and a fraction of a quadrant, which is
/// then converted to an angle of at most π/4. So `x = 0.5, k = 1` has no error at all in
/// its quadrant, and no digit of `x` is lost to converting `x·k·π/2` to radians.
fn sin_cos_quarter_turns(x: Real, k: u32) -> (f64, f64) {
    let sign = |(s, c): (f64, f64)| (if x.is_negative() { -s } else { s }, c);
    let m = u128::from(x.mantissa()) * u128::from(k);
    let e = i32::from(x.exponent());
    let (quadrant, rest, decimals) = if x.is_zero() {
        (0, 0, 0)
    } else if e >= 9 {
        // An integer m·10^(e−9): only its remainder modulo 4 matters.
        let tens = (0..e - 9).fold(1u128, |p, _| p * 10 % 4);
        ((m % 4) * tens % 4, 0, 0)
    } else if e < -27 {
        // Far below a quadrant: no reduction is needed.
        return sign((x.abs().to_f64() * f64::from(k) * FRAC_PI_2).sin_cos());
    } else {
        let unit = 10u128.pow(u32::try_from(9 - e).or_invariant(0));
        let r = m % (4 * unit);
        (r / unit, r % unit, 9 - e)
    };
    let unit = 10u128.pow(u32::try_from(decimals).or_invariant(0));
    // Above 45° use the complement, which is exact.
    let flipped = rest * 2 > unit;
    let kept = if flipped { unit - rest } else { rest };
    let (s0, c0) = if kept == 0 {
        (0.0, 1.0)
    } else {
        let fraction: f64 = format!("{kept}e-{decimals}").parse().or_invariant(0.0);
        let (s, c) = (fraction * FRAC_PI_2).sin_cos();
        if flipped { (c, s) } else { (s, c) }
    };
    sign(rotate_quadrants(quadrant, (s0, c0)))
}

/// ln 10 to 27 decimals, as an integer.
const LN_10_E27: u128 = 2_302_585_092_994_045_684_017_991_455;

/// π/2 to 36 decimals, as an integer.
const HALF_PI_E36: u128 = 1_570_796_326_794_896_619_231_321_691_639_751_442;

/// The sine and cosine of `y·ln 10`.
///
/// For `1 ≤ |y| < 10⁸` the product is formed exactly in 128-bit decimal (ln 10 held to 27
/// decimals) and reduced by an exact multiple of π/2 (held to 36 decimals), as
/// [`sci::sin_cos`] does for a radian angle. Outside that range the product is formed in
/// `f64`, which is accurate there (below 1) or as accurate as the angle can be (above 10⁸).
fn sin_cos_ln10(y: Real) -> (f64, f64) {
    let a = y.abs();
    let limit = Real::from_scaled(false, 100_000_000, 0);
    let (s, c) = if a < Real::ONE || a >= limit {
        (a.to_f64() * LN_10).sin_cos()
    } else {
        // a = m·10^−d with d = 9 − e from 2 to 9, so a·ln 10 = P·10^−(27 + d).
        let d = u32::try_from(9 - i32::from(a.exponent())).or_invariant(9);
        let product = u128::from(a.mantissa()) * LN_10_E27;
        // π/2 at the same scale: 10^−(27 + d) units.
        let half_pi = HALF_PI_E36 / 10u128.pow(9 - d);
        let k = (product + half_pi / 2) / half_pi;
        let (negative, magnitude) = if product >= k * half_pi {
            (false, product - k * half_pi)
        } else {
            (true, k * half_pi - product)
        };
        let r: f64 = format!("{magnitude}e-{}", 27 + d).parse().or_invariant(0.0);
        rotate_quadrants(k, (if negative { -r } else { r }).sin_cos())
    };
    (if y.is_negative() { -s } else { s }, c)
}

/// `yˣ = e^(x LN y)` (p. 62).
///
/// - Real `y` and `x` give the real `yˣ` when it is defined, so `2³ = 8` exactly.
/// - An integer `x` up to 1024 in magnitude is computed by repeated multiplication, so
///   `(1 + i)⁸` is exactly `16`.
/// - `0ˣ` is `0` when Re(x) > 0 and an error otherwise. *The value for Re(x) > 0 is
///   unverified.*
/// - For a negative real or pure imaginary `y`, arg `y` is a multiple of π/2 (the upper
///   side of the cut of LN for negative `y`), and the part Re(x)·arg `y` of the angle is
///   reduced exactly in quarter-turns. So `(−4)^0.5` is exactly `2i`, and `i^1234567.895`
///   is as accurate as the 10-digit result allows.
/// - In every other case the angle Im(p) of `e^p` with `p = x LN y` is formed in `f64`.
///   Its error is about 10⁻¹⁶·|Im p|, so the result is right to 10 digits while
///   |Im p| is below about 10⁶ and loses digits beyond that (measured 8×10⁻¹⁰ at 10⁷ and 2.4×10⁻⁹ at 10⁸ for 2^(iy)).
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `y` is zero and Re(x) ≤ 0.
pub fn power(y: Complex, x: Complex) -> ComplexResult {
    if y.is_real()
        && x.is_real()
        && let Ok(r) = sci::power(y.re, x.re)
    {
        return Ok(from_real(r));
    }
    if y.is_zero() {
        return if x.re > Real::ZERO {
            Ok(Arith {
                value: Complex::ZERO,
                overflow: false,
            })
        } else {
            Err(Error::ImproperMath)
        };
    }
    if x.is_real()
        && let Some(n) = x.re.to_integer()
        && n <= MAX_INTEGER_POWER
        && let Some((re, im)) = integer_power(y, n, x.re.is_negative())
    {
        return finish(re, im);
    }
    if y.re.is_zero() || (y.is_real() && y.re.is_negative()) {
        // arg y is a multiple of π/2: +π/2 or −π/2 for a pure imaginary y, π for a
        // negative real one. The part x_re·arg y of the angle is reduced exactly.
        let (quarters, upward) = if y.re.is_zero() {
            (1, !y.im.is_negative())
        } else {
            (2, true)
        };
        let length = ln_abs(y.re, y.im);
        let theta = f64::from(quarters) * FRAC_PI_2 * if upward { 1.0 } else { -1.0 };
        let (xr, xi) = (x.re.to_f64(), x.im.to_f64());
        let magnitude = (xr * length - xi * theta).exp();
        let (sa, ca) = sin_cos_quarter_turns(x.re, quarters);
        let exact = (ca, if upward { sa } else { -sa });
        let (sb, cb) = (xi * length).sin_cos();
        let (c, s) = mul_c(exact, (cb, sb));
        return finish(mul_f(magnitude, c), mul_f(magnitude, s));
    }
    let log = (ln_abs(y.re, y.im), y.im.to_f64().atan2(y.re.to_f64()));
    let (p, q) = mul_c((x.re.to_f64(), x.im.to_f64()), log);
    let (re, im) = exp_f64(p, q);
    finish(re, im)
}

/// `sin z = sin x cosh y + i cos x sinh y`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn sin(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::sin(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (s, c) = sci::sin_cos(z.re, AngleMode::Rad);
    let y = z.im.to_f64();
    finish(mul_f(s, y.cosh()), mul_f(c, y.sinh()))
}

/// `cos z = cos x cosh y − i sin x sinh y`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn cos(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::cos(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (s, c) = sci::sin_cos(z.re, AngleMode::Rad);
    let y = z.im.to_f64();
    finish(mul_f(c, y.cosh()), -mul_f(s, y.sinh()))
}

/// `tan` of `angle + i·hyp` as `(real, imaginary)`, or `None` at a pole.
///
/// Uses `tan(a + ib) = (sin a cos a sech² b + i tanh b) / (cos² a + sin² a tanh² b)`, which
/// stays finite for a large `b`.
fn tan_parts(angle: Real, hyp: Real) -> Option<(f64, f64)> {
    let (s, c) = sci::sin_cos(angle, AngleMode::Rad);
    let b = hyp.to_f64();
    let h = b.tanh();
    let cosh = b.cosh();
    let sech2 = if cosh.is_infinite() {
        0.0
    } else {
        1.0 / (cosh * cosh)
    };
    let den = c * c + s * s * h * h;
    (den != 0.0).then(|| (mul_f(mul_f(s, c), sech2) / den, h / den))
}

/// `tan z = sin z / cos z`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `cos z` is zero, which no 10-digit `z` reaches.
pub fn tan(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::tan(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (re, im) = tan_parts(z.re, z.im).ok_or(Error::ImproperMath)?;
    finish(re, im)
}

/// `sinh z = sinh x cos y + i cosh x sin y`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn sinh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::sinh) {
        return Ok(r);
    }
    let (s, c) = sci::sin_cos(z.im, AngleMode::Rad);
    let x = z.re.to_f64();
    finish(mul_f(x.sinh(), c), mul_f(x.cosh(), s))
}

/// `cosh z = cosh x cos y + i sinh x sin y`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn cosh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::cosh) {
        return Ok(r);
    }
    let (s, c) = sci::sin_cos(z.im, AngleMode::Rad);
    let x = z.re.to_f64();
    finish(mul_f(x.cosh(), c), mul_f(x.sinh(), s))
}

/// `tanh z = sinh z / cosh z`, computed as `−i tan(iz)`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `cosh z` is zero, which no 10-digit `z` reaches.
pub fn tanh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::tanh) {
        return Ok(r);
    }
    let (re, im) = tan_parts(z.im.negated(), z.re).ok_or(Error::ImproperMath)?;
    finish(im, -re)
}

/// The first-quadrant arcsine of `x + iy` for `x, y ≥ 0`, as
/// `(Re asin, Re acos, Im asin)`.
///
/// This is the algorithm of Hull, Fairgrieve and Tang: `A = (|z + 1| + |z − 1|)/2`, with
/// `A − 1` and `A − x` built from sums of positive terms so that nothing cancels near
/// `z = ±1` or the real axis. The offsets `x ± 1` are exact for `x` near 1.
fn asin_quadrant(x: Real, y: Real) -> (f64, f64, f64) {
    let (xf, yf) = (x.to_f64(), y.to_f64());
    let xp1 = xf + 1.0;
    let xm1 = minus_one(x);
    let r = xp1.hypot(yf);
    let s = xm1.hypot(yf);
    let a = 0.5 * (r + s);
    let y2 = yf * yf;
    let a_minus_x = if xm1 <= 0.0 {
        0.5 * (y2 / (r + xp1) + (s - xm1))
    } else {
        0.5 * (y2 / (r + xp1) + y2 / (s + xm1))
    };
    let a_minus_1 = if xm1 < 0.0 {
        0.5 * (y2 / (r + xp1) + y2 / (s - xm1))
    } else {
        0.5 * (y2 / (r + xp1) + s + xm1)
    };
    let root = ((a + xf) * a_minus_x).sqrt();
    let im = if a <= 1.5 {
        (a_minus_1 + (a_minus_1 * (a + 1.0)).sqrt()).ln_1p()
    } else {
        (a + ((a - 1.0) * (a + 1.0)).sqrt()).ln()
    };
    (xf.atan2(root), root.atan2(xf), im)
}

/// `true` if `asin z` has a negative imaginary part: Im z < 0, or `z` real above 1.
///
/// On the real axis, outside the real domain, the cut takes the value of the side it is
/// continuous with: below the axis for `z > 1`, above it for `z < −1`.
fn asin_im_negative(z: Complex) -> bool {
    if z.im.is_zero() {
        !z.re.is_negative()
    } else {
        z.im.is_negative()
    }
}

/// `SIN⁻¹ z`, with real part in [−π/2, π/2].
///
/// The cuts are the real axis beyond ±1. `z > 1` belongs to the lower half-plane and
/// `z < −1` to the upper one, so `SIN⁻¹(−z) = −SIN⁻¹(z)` holds everywhere:
/// `SIN⁻¹ 2.404 = 1.570796327 − 1.523910918i` (Owner's Handbook p. 133, Advanced Functions
/// Handbook p. 61).
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::complex::{Complex, asin};
/// use hp15c_core::Real;
///
/// let x = Complex::real(Real::from_scaled(false, 2404, -3));
/// let w = asin(x).unwrap().value;
/// assert_eq!(w.re.to_string(), "1.570796327E0");
/// assert_eq!(w.im.to_string(), "-1.523910918E0");
/// ```
pub fn asin(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::asin(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (a, _, b) = asin_quadrant(z.re.abs(), z.im.abs());
    finish(
        if z.re.is_negative() { -a } else { a },
        if asin_im_negative(z) { -b } else { b },
    )
}

/// `COS⁻¹ z = π/2 − SIN⁻¹ z`, with real part in [0, π].
///
/// The cuts are the real axis beyond ±1: `z > 1` belongs to the lower half-plane of the
/// argument (`COS⁻¹ 2.404` is `+1.523910918i`) and `z < −1` to the upper one (p. 61).
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn acos(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::acos(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (_, c, b) = asin_quadrant(z.re.abs(), z.im.abs());
    finish(
        if z.re.is_negative() { PI - c } else { c },
        if asin_im_negative(z) { b } else { -b },
    )
}

/// `TAN⁻¹ z`, with real part in [−π/2, π/2], from
/// `Re = ½ atan2(2x, 1 − x² − y²)` and `Im = ¼ ln((x² + (y + 1)²)/(x² + (y − 1)²))`.
///
/// The cuts run along the imaginary axis from `i` up and from `−i` down. The upper cut
/// belongs to the right half-plane and the lower cut to the left one, so the real part
/// on the axis is `+π/2` for `y > 1` and `−π/2` for `y < −1` (p. 61).
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] at the poles `z = ±i`.
pub fn atan(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, |x| sci::atan(x, AngleMode::Rad)) {
        return Ok(r);
    }
    let (xf, y_abs) = (z.re.to_f64(), z.im.abs());
    let ym1 = minus_one(y_abs);
    let den = xf * xf + ym1 * ym1;
    if den == 0.0 {
        return Err(Error::ImproperMath);
    }
    let im = 0.25 * (4.0 * y_abs.to_f64() / den).ln_1p();
    let yf = z.im.to_f64();
    let d = match excess_over_one(z.re, z.im) {
        Some(excess) => -excess,
        None => 1.0 - xf * xf - yf * yf,
    };
    let mut re = 0.5 * (2.0 * xf).atan2(d);
    if z.re.is_zero() && z.im.is_negative() {
        // On the imaginary axis the real part is +π/2 above i and −π/2 below −i.
        re = -re;
    }
    finish(re, if z.im.is_negative() { -im } else { im })
}

/// `SINH⁻¹ z = −i SIN⁻¹(iz)` (p. 62).
///
/// The cuts are the imaginary axis beyond ±i, inherited from [`asin`]: `SINH⁻¹(iy)` has
/// real part `cosh⁻¹ y ≥ 0` for `y > 1` and `−cosh⁻¹|y|` for `y < −1`.
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn asinh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::asinh) {
        return Ok(r);
    }
    let w = asin(Complex::new(z.im.negated(), z.re))?;
    Ok(Arith {
        value: Complex::new(w.value.im, w.value.re.negated()),
        overflow: w.overflow,
    })
}

/// `COSH⁻¹ z`, with real part ≥ 0 and imaginary part in (−π, π].
///
/// The cut is the real axis below 1 and it belongs to the upper half-plane:
/// `COSH⁻¹(−2)` is `1.316957897 + iπ` and `COSH⁻¹(0.5)` is `1.047197551i` (p. 62).
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn acosh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::acosh) {
        return Ok(r);
    }
    let (_, c, b) = asin_quadrant(z.re.abs(), z.im.abs());
    let angle = if z.re.is_negative() { PI - c } else { c };
    finish(b, if z.im.is_negative() { -angle } else { angle })
}

/// `TANH⁻¹ z = −i TAN⁻¹(iz)` (p. 62).
///
/// The cuts are the real axis beyond ±1, inherited from [`atan`]: `TANH⁻¹ x` has imaginary
/// part `−π/2` for `x > 1` and `+π/2` for `x < −1`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] at the poles `z = ±1`.
pub fn atanh(z: Complex) -> ComplexResult {
    if let Some(r) = real_answer(z, sci::atanh) {
        return Ok(r);
    }
    let w = atan(Complex::new(z.im.negated(), z.re))?;
    Ok(Arith {
        value: Complex::new(w.value.im, w.value.re.negated()),
        overflow: w.overflow,
    })
}

/// Applies a one-number function to `z`, or returns `None` for a function that ignores
/// the imaginary part (INT, FRAC, RND, x!, →H.MS, →H, →RAD and →DEG).
pub fn monadic(f: MonadicFn, z: Complex) -> Option<ComplexResult> {
    Some(match f {
        MonadicFn::Sqrt => sqrt(z),
        MonadicFn::Square => Ok(square(z)),
        MonadicFn::Exp => exp(z),
        MonadicFn::Ln => ln(z),
        MonadicFn::Exp10 => exp10(z),
        MonadicFn::Log10 => log10(z),
        MonadicFn::Reciprocal => reciprocal(z),
        MonadicFn::Abs => abs(z),
        MonadicFn::Sin => sin(z),
        MonadicFn::Cos => cos(z),
        MonadicFn::Tan => tan(z),
        MonadicFn::Asin => asin(z),
        MonadicFn::Acos => acos(z),
        MonadicFn::Atan => atan(z),
        MonadicFn::Sinh => sinh(z),
        MonadicFn::Cosh => cosh(z),
        MonadicFn::Tanh => tanh(z),
        MonadicFn::Asinh => asinh(z),
        MonadicFn::Acosh => acosh(z),
        MonadicFn::Atanh => atanh(z),
        MonadicFn::Int
        | MonadicFn::Frac
        | MonadicFn::Round
        | MonadicFn::Factorial
        | MonadicFn::ToHms
        | MonadicFn::ToHours
        | MonadicFn::ToRad
        | MonadicFn::ToDeg => return None,
    })
}

/// Applies a two-number function to `y` and `x`, or returns `None` for Py,x and Cy,x,
/// which ignore the imaginary parts.
pub fn dyadic(f: DyadicFn, y: Complex, x: Complex) -> Option<ComplexResult> {
    match f {
        DyadicFn::Power => Some(power(y, x)),
        DyadicFn::Permutations | DyadicFn::Combinations => None,
    }
}

/// `→P` in Complex mode: replaces `a + ib` with `r + iθ`, with θ in `mode` units in
/// (−180°, 180°].
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_polar(z: Complex, mode: AngleMode) -> ComplexResult {
    let (r, theta) = conv::to_polar(z.re, z.im, mode)?;
    Ok(pair(r, theta))
}

/// `→R` in Complex mode: replaces `r + iθ`, with θ in `mode` units, by `r cos θ + i r sin θ`.
///
/// The angle is reduced exactly in its own units, so `r + i·180°` gives exactly `−r + 0i`
/// (Advanced Functions Handbook p. 58).
///
/// # Errors
///
/// Never fails for valid values; the `Result` keeps the signature uniform.
pub fn to_rect(z: Complex, mode: AngleMode) -> ComplexResult {
    let (a, b) = conv::to_rect(z.re, z.im, mode)?;
    Ok(pair(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number from decimal text, rounded to 10 digits like keyed-in input.
    fn r(text: &str) -> Real {
        let value: f64 = text.parse().unwrap();
        Real::from_f64(value).unwrap().value
    }

    fn z(re: &str, im: &str) -> Complex {
        Complex::new(r(re), r(im))
    }

    /// Asserts both parts exactly, to 10 digits, and the overflow flag.
    #[track_caller]
    fn assert_result(actual: ComplexResult, re: &str, im: &str, overflow: bool) {
        let got = actual.unwrap_or_else(|e| panic!("unexpected {e:?}"));
        assert_eq!(
            (
                got.value.re.to_string(),
                got.value.im.to_string(),
                got.overflow
            ),
            (r(re).to_string(), r(im).to_string(), overflow)
        );
    }

    #[track_caller]
    fn assert_value(actual: ComplexResult, re: &str, im: &str) {
        assert_result(actual, re, im, false);
    }

    fn call(name: &str, y: Complex, x: Option<Complex>) -> ComplexResult {
        let x = x.unwrap_or(Complex::ZERO);
        match name {
            "sqrt" => sqrt(y),
            "sq" => Ok(square(y)),
            "ln" => ln(y),
            "log" => log10(y),
            "exp" => exp(y),
            "exp10" => exp10(y),
            "inv" => reciprocal(y),
            "abs" => abs(y),
            "sin" => sin(y),
            "cos" => cos(y),
            "tan" => tan(y),
            "asin" => asin(y),
            "acos" => acos(y),
            "atan" => atan(y),
            "sinh" => sinh(y),
            "cosh" => cosh(y),
            "tanh" => tanh(y),
            "asinh" => asinh(y),
            "acosh" => acosh(y),
            "atanh" => atanh(y),
            "div" => div(y, x),
            "pow" => power(y, x),
            other => panic!("no function {other}"),
        }
    }

    /// Checks rows of the form `name args… -> re im`, where the arguments are the real and
    /// imaginary parts of `y` and, for a two-number function, of `x`.
    #[track_caller]
    fn check_cases(rows: &[&str]) {
        for row in rows {
            let (input, expected) = row.split_once(" -> ").unwrap();
            let words: Vec<&str> = input.split(' ').collect();
            let w = (words.len() == 5).then(|| z(words[3], words[4]));
            let got =
                call(words[0], z(words[1], words[2]), w).unwrap_or_else(|e| panic!("{row}: {e:?}"));
            let (ere, eim) = expected.split_once(' ').unwrap();
            assert_eq!(
                (got.value.re.to_string(), got.value.im.to_string()),
                (r(ere).to_string(), r(eim).to_string()),
                "{row}"
            );
        }
    }

    /// Each function at ordinary points, in all four quadrants. The expected values are
    /// `cmath` results rounded to 10 digits.
    #[test]
    fn ordinary_points() {
        check_cases(ORDINARY);
    }

    /// Each branch cut, from both sides and on it (Advanced Functions Handbook pp. 60-62).
    /// On the cut the value is the one of the side the figures give: the lower side for
    /// SIN⁻¹ and COS⁻¹ above 1, the upper side below −1, the right side of TAN⁻¹ above `i`,
    /// the left side below `−i`, and so on. The expected values are `cmath` results at the
    /// point itself, or on the side the cut belongs to.
    #[test]
    fn branch_cuts() {
        check_cases(CUTS);
    }

    const ORDINARY: &[&str] = &[
        "sqrt 2 3 -> 1.674149228 0.8959774761",
        "sqrt -2 3 -> 0.8959774761 1.674149228",
        "sqrt -2 -3 -> 0.8959774761 -1.674149228",
        "sqrt 2 -3 -> 1.674149228 -0.8959774761",
        "sqrt 1e-05 100000 -> 223.6067978 223.6067977",
        "sqrt -3e-30 4e-30 -> 1e-15 2e-15",
        "ln 2 3 -> 1.282474679 0.9827937232",
        "ln -2 3 -> 1.282474679 2.15879893",
        "ln -2 -3 -> 1.282474679 -2.15879893",
        "ln 2 -3 -> 1.282474679 -0.9827937232",
        "ln 1e+50 1e+50 -> 115.4758282 0.7853981634",
        "ln 3e-40 -4e-40 -> -90.49396581 -0.927295218",
        "log 2 3 -> 0.5569716762 0.4268218909",
        "log -2 3 -> 0.5569716762 0.937554463",
        "log -2 -3 -> 0.5569716762 -0.937554463",
        "log 2 -3 -> 0.5569716762 -0.4268218909",
        "log -100 0 -> 2 1.364376354",
        "exp 2 3 -> -7.315110095 1.042743656",
        "exp -2 3 -> -0.1339809149 0.01909851626",
        "exp -2 -3 -> -0.1339809149 -0.01909851626",
        "exp 2 -3 -> -7.315110095 -1.042743656",
        "exp 0 1.5 -> 0.07073720167 0.9974949866",
        "exp 50 -20 -> 2.115785322e+21 -4.733352289e+21",
        "exp10 2 3 -> 81.12146528 58.47484818",
        "exp10 -2 3 -> 0.008112146528 0.005847484818",
        "exp10 -1.5 -2 -> -0.003384063484 0.031441185",
        "exp10 0.5 0.25 -> 2.652647084 1.721471304",
        "inv 3 4 -> 0.12 -0.16",
        "inv -2 3 -> -0.1538461538 -0.2307692308",
        "inv -2 -3 -> -0.1538461538 0.2307692308",
        "inv 0.001 -0.002 -> 200 400",
        "inv 1e+50 1e+50 -> 5e-51 -5e-51",
        "sin 2 3 -> 9.154499147 -4.16890696",
        "sin -2 3 -> -9.154499147 -4.16890696",
        "sin -2 -3 -> -9.154499147 4.16890696",
        "sin 2 -3 -> 9.154499147 4.16890696",
        "sin 100 0.5 -> -0.5709910448 0.4493503162",
        "cos 2 3 -> -4.189625691 -9.109227894",
        "cos -2 3 -> -4.189625691 9.109227894",
        "cos -2 -3 -> -4.189625691 -9.109227894",
        "cos 2 -3 -> -4.189625691 9.109227894",
        "cos 100 0.5 -> 0.9723731507 0.2638647584",
        "tan 2 3 -> -0.003764025642 1.003238627",
        "tan -2 3 -> 0.003764025642 1.003238627",
        "tan -2 -3 -> 0.003764025642 -1.003238627",
        "tan 2 -3 -> -0.003764025642 -1.003238627",
        "tan 1.5707963 0.001 -> 0.02679488767 1000.000333",
        "tan 1 30 -> 1.592454541e-26 1",
        "tan 1 -30 -> 1.592454541e-26 -1",
        "asin 2 3 -> 0.5706527843 1.98338703",
        "asin -2 3 -> -0.5706527843 1.98338703",
        "asin -2 -3 -> -0.5706527843 -1.98338703",
        "asin 2 -3 -> 0.5706527843 -1.98338703",
        "asin 0.5 0.5 -> 0.4522784472 0.530637531",
        "asin 1e-05 2e-05 -> 9.999999998e-06 2e-05",
        "asin 1e+10 1e+10 -> 0.7853981634 24.0655717",
        "acos 2 3 -> 1.000143542 -1.98338703",
        "acos -2 3 -> 2.141449111 -1.98338703",
        "acos -2 -3 -> 2.141449111 1.98338703",
        "acos 2 -3 -> 1.000143542 1.98338703",
        "acos 0.5 0.5 -> 1.11851788 -0.530637531",
        "acos 1e-05 2e-05 -> 1.570786327 -2e-05",
        "atan 2 3 -> 1.40992105 0.229072683",
        "atan -2 3 -> -1.40992105 0.229072683",
        "atan -2 -3 -> -1.40992105 -0.229072683",
        "atan 2 -3 -> 1.40992105 -0.229072683",
        "atan 0.5 0.5 -> 0.5535743589 0.4023594781",
        "atan 1e-05 2e-05 -> 1e-05 2e-05",
        "atan 1e+10 1e+10 -> 1.570796327 5e-11",
        "sinh 2 3 -> -3.59056459 0.5309210862",
        "sinh -2 3 -> 3.59056459 0.5309210862",
        "sinh -2 -3 -> 3.59056459 -0.5309210862",
        "sinh 2 -3 -> -3.59056459 -0.5309210862",
        "cosh 2 3 -> -3.724545505 0.51182257",
        "cosh -2 3 -> -3.724545505 -0.51182257",
        "cosh -2 -3 -> -3.724545505 0.51182257",
        "cosh 2 -3 -> -3.724545505 -0.51182257",
        "tanh 2 3 -> 0.965385879 -0.009884375038",
        "tanh -2 3 -> -0.965385879 -0.009884375038",
        "tanh -2 -3 -> -0.965385879 0.009884375038",
        "tanh 2 -3 -> 0.965385879 0.009884375038",
        "tanh 30 1 -> 1 1.592454541e-26",
        "asinh 2 3 -> 1.968637926 0.9646585044",
        "asinh -2 3 -> -1.968637926 0.9646585044",
        "asinh -2 -3 -> -1.968637926 -0.9646585044",
        "asinh 2 -3 -> 1.968637926 -0.9646585044",
        "asinh 0.5 0.5 -> 0.530637531 0.4522784472",
        "asinh 1e-05 2e-05 -> 1e-05 2e-05",
        "acosh 2 3 -> 1.98338703 1.000143542",
        "acosh -2 3 -> 1.98338703 2.141449111",
        "acosh -2 -3 -> 1.98338703 -2.141449111",
        "acosh 2 -3 -> 1.98338703 -1.000143542",
        "acosh 0.5 0.5 -> 0.530637531 1.11851788",
        "acosh 1e-05 2e-05 -> 2e-05 1.570786327",
        "atanh 2 3 -> 0.1469466662 1.338972522",
        "atanh -2 3 -> -0.1469466662 1.338972522",
        "atanh -2 -3 -> -0.1469466662 -1.338972522",
        "atanh 2 -3 -> 0.1469466662 -1.338972522",
        "atanh 0.5 0.5 -> 0.4023594781 0.5535743589",
        "atanh 1e-05 2e-05 -> 9.999999996e-06 2e-05",
        "div 1.2 4.7 2.7 3.2 -> 1.042783799 0.5048488306",
        "div 3 -4 -1 2 -> -2.2 -0.4",
        "div 1e+99 1e+99 1e+90 -1e+90 -> 0 1000000000",
        "div 1e-99 3e-99 2e-99 -1e-99 -> -0.2 1.4",
        "div 5 0 0 2 -> 0 -2.5",
        "div 1 2 3 0 -> 0.3333333333 0.6666666667",
        "div 1 1 1e-99 1e-99 -> 1e+99 0",
        "pow 2 3 1.5 -0.5 -> 7.52810571 8.280450104",
        "pow -8 6 3 0 -> 352 936",
        "pow 1 1 8 0 -> 16 0",
        "pow 0 1 -2 0 -> -1 -0",
        "pow 2 0 3 4 -> -7.461496615 2.885492726",
        "pow -4 0 0.5 0 -> 0 2",
        "pow -8 0 0.3333333333 0 -> 1 1.732050807",
        "pow 0.5 0.5 -3 0 -> -2 -2",
        "pow 2 3 0.5 0 -> 1.674149228 0.8959774761",
        "pow 1 1 0 1 -> 0.4288290063 0.1548717525",
        "pow -2 0 1.5 0 -> 0 -2.828427125",
        "pow 3 4 -1 0 -> 0.12 -0.16",
    ];

    const CUTS: &[&str] = &[
        "sqrt -4 0 -> 0 2",
        "sqrt -4 1e-05 -> 2.5e-06 2",
        "sqrt -4 -1e-05 -> 2.5e-06 -2",
        "ln -2 0 -> 0.6931471806 3.141592654",
        "ln -2 1e-05 -> 0.6931471806 3.141587654",
        "ln -2 -1e-05 -> 0.6931471806 -3.141587654",
        "log -2 0 -> 0.3010299957 1.364376354",
        "log -2 1e-05 -> 0.3010299957 1.364374182",
        "log -2 -1e-05 -> 0.3010299957 -1.364374182",
        "asin 2.404 0 -> 1.570796327 -1.523910918",
        "asin 2.404 1e-05 -> 1.570791753 1.523910918",
        "asin 2.404 -1e-05 -> 1.570791753 -1.523910918",
        "asin -2.404 0 -> -1.570796327 1.523910918",
        "asin -2.404 1e-05 -> -1.570791753 1.523910918",
        "asin -2.404 -1e-05 -> -1.570791753 -1.523910918",
        "acos 2.404 0 -> 0 1.523910918",
        "acos 2.404 1e-05 -> 4.574268681e-06 -1.523910918",
        "acos 2.404 -1e-05 -> 4.574268681e-06 1.523910918",
        "acos -2.404 0 -> 3.141592654 -1.523910918",
        "acos -2.404 1e-05 -> 3.141588079 -1.523910918",
        "acos -2.404 -1e-05 -> 3.141588079 1.523910918",
        "atan 0 2 -> 1.570796327 0.5493061443",
        "atan 1e-05 2 -> 1.570792993 0.5493061443",
        "atan -1e-05 2 -> -1.570792993 0.5493061443",
        "atan 0 -2 -> -1.570796327 -0.5493061443",
        "atan 1e-05 -2 -> 1.570792993 -0.5493061443",
        "atan -1e-05 -2 -> -1.570792993 -0.5493061443",
        "asinh 0 2 -> 1.316957897 1.570796327",
        "asinh 1e-05 2 -> 1.316957897 1.570790553",
        "asinh -1e-05 2 -> -1.316957897 1.570790553",
        "asinh 0 -2 -> -1.316957897 -1.570796327",
        "asinh 1e-05 -2 -> 1.316957897 -1.570790553",
        "asinh -1e-05 -2 -> -1.316957897 -1.570790553",
        "acosh -2 0 -> 1.316957897 3.141592654",
        "acosh -2 1e-05 -> 1.316957897 3.14158688",
        "acosh -2 -1e-05 -> 1.316957897 -3.14158688",
        "acosh 0.5 0 -> 0 1.047197551",
        "acosh 0.5 1e-05 -> 1.154700538e-05 1.047197551",
        "acosh 0.5 -1e-05 -> 1.154700538e-05 -1.047197551",
        "acosh -0.5 0 -> 0 2.094395102",
        "acosh 0 0 -> 0 1.570796327",
        "atanh 2 0 -> 0.5493061443 -1.570796327",
        "atanh 2 1e-05 -> 0.5493061443 1.570792993",
        "atanh 2 -1e-05 -> 0.5493061443 -1.570792993",
        "atanh -2 0 -> -0.5493061443 1.570796327",
        "atanh -2 1e-05 -> -0.5493061443 1.570792993",
        "atanh -2 -1e-05 -> -0.5493061443 -1.570792993",
    ];

    #[test]
    fn four_functions_are_exact() {
        // 2 + 3i plus 4 + 5i, Owner's Handbook p. 122.
        assert_value(Ok(add(z("2", "3"), z("4", "5"))), "6", "8");
        assert_value(Ok(sub(z("2", "3"), z("4", "5"))), "-2", "-2");
        assert_value(Ok(mul(z("1", "2"), z("3", "4"))), "-5", "10");
        // a² − b² for a = 1.234567891 and b = 1.234567892 cancels to −2.469135783E-9: the
        // products are exact before the subtraction, so no digit is lost.
        let w = z("1.234567891", "1.234567892");
        assert_value(Ok(mul(w, w)), "-2.469135783e-9", "3.048315757");
        assert_value(Ok(square(w)), "-2.469135783e-9", "3.048315757");
        assert_value(
            Ok(mul(w, Complex::new(w.re, w.im.negated()))),
            "3.048315757",
            "0",
        );
        // A component rounds once: 1.000000001 × 1.5 = 1.5000000015 rounds up.
        assert_value(
            Ok(mul(z("1.000000001", "0"), z("1.5", "1"))),
            "1.500000002",
            "1.000000001",
        );
        // Division by a complex number, a real number and a purely imaginary number.
        assert_value(div(z("1", "0"), z("3", "4")), "0.12", "-0.16");
        assert_value(div(z("0", "1"), z("0", "2")), "0.5", "0");
        assert_value(div(z("1", "2"), z("0", "-4")), "-0.5", "0.25");
        assert_eq!(
            arith(ArithOp::Add, z("1", "1"), z("2", "2")).unwrap().value,
            z("3", "3")
        );
        assert_eq!(
            arith(ArithOp::Div, z("1", "1"), Complex::ZERO),
            Err(Error::ImproperMath)
        );
    }

    #[test]
    fn division_by_a_real_divisor_rounds_like_real_division() {
        // Each part is divided by the real number and rounded once, as real division does.
        let q = div(z("7", "1.000000001"), z("3", "0")).unwrap().value;
        assert_eq!(q.re, r("7").divided_by(r("3")).unwrap().value);
        assert_eq!(q.im, r("1.000000001").divided_by(r("3")).unwrap().value);
    }

    #[test]
    fn real_in_real_out() {
        type Pair = (
            fn(Complex) -> ComplexResult,
            fn(Real) -> Result<Arith, Error>,
        );
        let table: [(Pair, &str); 14] = [
            ((sqrt, sci::sqrt), "16"),
            ((ln, sci::ln), "2"),
            ((log10, sci::log10), "1000"),
            ((exp, sci::exp), "1"),
            ((exp10, sci::exp10), "3"),
            ((reciprocal, sci::reciprocal), "8"),
            ((sinh, sci::sinh), "1"),
            ((cosh, sci::cosh), "1"),
            ((tanh, sci::tanh), "1"),
            ((asinh, sci::asinh), "1"),
            ((acosh, sci::acosh), "2"),
            ((atanh, sci::atanh), "0.5"),
            ((exp, sci::exp), "-3.5"),
            ((sqrt, sci::sqrt), "2"),
        ];
        for ((complex_fn, real_fn), x) in table {
            let expected = real_fn(r(x)).unwrap();
            let got = complex_fn(Complex::real(r(x))).unwrap();
            assert_eq!(got.value, Complex::real(expected.value), "x = {x}");
            assert_eq!(got.overflow, expected.overflow);
        }
        // The angle functions use radians whatever the angle mode.
        type ComplexFn = fn(Complex) -> ComplexResult;
        let rad_table: [(ComplexFn, &str, &str); 6] = [
            (sin, "1", "0.8414709848"),
            (cos, "1", "0.5403023059"),
            (tan, "1", "1.557407725"),
            (asin, "0.5", "0.5235987756"),
            (acos, "0.5", "1.047197551"),
            (atan, "1", "0.7853981634"),
        ];
        for (f, x, expected) in rad_table {
            assert_value(f(z(x, "0")), expected, "0");
        }
        // Exact results stay exact.
        assert_value(power(z("2", "0"), z("3", "0")), "8", "0");
        assert_value(power(z("-2", "0"), z("3", "0")), "-8", "0");
        assert_value(power(z("0", "0"), z("2", "0")), "0", "0");
        assert_value(power(z("2", "0"), z("0.5", "0")), "1.414213562", "0");
        assert_value(sqrt(z("16", "0")), "4", "0");
        assert_value(Ok(square(z("1.5", "0"))), "2.25", "0");
        assert_value(abs(z("-3", "0")), "3", "0");
        assert_value(abs(z("3", "4")), "5", "0");
        assert_value(log10(z("1000", "0")), "3", "0");
    }

    /// A real argument outside the real function's domain gives the complex value (Owner's
    /// Handbook p. 133).
    #[test]
    fn complex_values_of_real_arguments() {
        assert_value(sqrt(z("-5", "0")), "0", "2.236067977");
        assert_value(sqrt(z("-4", "0")), "0", "2");
        assert_value(ln(z("-1", "0")), "0", "3.141592654");
        assert_value(log10(z("-100", "0")), "2", "1.364376354");
        assert_value(asin(z("2.404", "0")), "1.570796327", "-1.523910918");
        assert_value(acos(z("2", "0")), "0", "1.316957897");
        assert_value(acosh(z("0", "0")), "0", "1.570796327");
        assert_value(acosh(z("-1", "0")), "0", "3.141592654");
        assert_value(atanh(z("3", "0")), "0.3465735903", "-1.570796327");
        assert_value(power(z("-4", "0"), z("0.5", "0")), "0", "2");
        assert_value(
            power(z("-8", "0"), z("0.3333333333", "0")),
            "1",
            "1.732050807",
        );
        // Real asin at the edge of its domain stays real.
        assert_value(asin(z("1", "0")), "1.570796327", "0");
        assert_value(atanh(z("0.9999999999", "0")), "11.85949906", "0");
    }

    /// Large angles, reduced exactly. The expected values come from a 70-digit `decimal`
    /// computation of cos and sin of y·ln 10 and x·π/2 with an exact reduction mod 2π.
    #[test]
    fn large_angles_are_reduced_exactly() {
        assert_value(
            exp10(z("0", "3.333333333e7")),
            "-0.3881076836",
            "0.9216140330",
        );
        assert_value(
            exp10(z("0", "9.999999999e7")),
            "0.9304841754",
            "-0.3663320889",
        );
        assert_value(
            power(z("0", "1"), z("1.234567895e7", "0")),
            "-0.07845909573",
            "-0.9969173337",
        );
    }

    #[test]
    fn integer_powers_are_exact() {
        assert_value(power(z("1", "1"), z("8", "0")), "16", "0");
        assert_value(power(z("1", "1"), z("2", "0")), "0", "2");
        assert_value(power(z("0", "1"), z("-2", "0")), "-1", "0");
        assert_value(power(z("1", "1"), z("-2", "0")), "0", "-0.5");
        assert_value(power(z("-8", "6"), z("3", "0")), "352", "936");
        assert_value(power(z("3", "4"), z("0", "0")), "1", "0");
        assert_value(power(z("3", "4"), z("-1", "0")), "0.12", "-0.16");
    }

    #[test]
    fn zero_base() {
        assert_value(power(Complex::ZERO, z("1", "1")), "0", "0");
        assert_value(power(Complex::ZERO, z("0.5", "-3")), "0", "0");
        for exponent in [z("0", "0"), z("-1", "0"), z("0", "1"), z("-1", "1")] {
            assert_eq!(
                power(Complex::ZERO, exponent),
                Err(Error::ImproperMath),
                "{exponent:?}"
            );
        }
    }

    #[test]
    fn undefined_points_are_errors() {
        let bad = Err(Error::ImproperMath);
        assert_eq!(reciprocal(Complex::ZERO), bad);
        assert_eq!(div(z("1", "1"), Complex::ZERO), bad);
        assert_eq!(div(Complex::ZERO, Complex::ZERO), bad);
        assert_eq!(ln(Complex::ZERO), bad);
        assert_eq!(log10(Complex::ZERO), bad);
        // The poles of TAN⁻¹ and TANH⁻¹.
        assert_eq!(atan(z("0", "1")), bad);
        assert_eq!(atan(z("0", "-1")), bad);
        assert_eq!(atanh(z("1", "0")), bad);
        assert_eq!(atanh(z("-1", "0")), bad);
        // Next to the poles the values are finite.
        assert_value(atanh(z("1.000000001", "0")), "10.70820651", "-1.570796327");
        assert_value(atan(z("0", "1.000000001")), "1.570796327", "10.70820651");
    }

    /// Cases where an intermediate `f64` product would overflow or underflow if the
    /// components were not scaled, or where the exact result is at the edge of the range.
    #[test]
    fn extreme_values() {
        assert_value(abs(z("6e98", "8e98")), "1e99", "0");
        assert_value(abs(z("3e-99", "4e-99")), "5e-99", "0");
        assert_result(abs(z("6e99", "8e99")), "9.999999999e99", "0", true);
        assert_value(reciprocal(z("1e-99", "1e-99")), "5e98", "-5e98");
        assert_value(reciprocal(z("3e-60", "4e-60")), "1.2e59", "-1.6e59");
        assert_value(reciprocal(z("1e99", "1e99")), "0", "0");
        assert_value(div(z("3e90", "4e90"), z("3e90", "4e90")), "1", "0");
        assert_value(div(z("1e-99", "1e-99"), z("1e99", "1e99")), "0", "0");
        assert_value(div(z("1e99", "1e99"), z("1e90", "-1e90")), "0", "1e9");
        assert_value(
            div(z("1e-99", "3e-99"), z("2e-99", "-1e-99")),
            "-0.2",
            "1.4",
        );
        assert_result(
            div(z("1e99", "1e99"), z("1e-99", "1e-99")),
            "9.999999999e99",
            "0",
            true,
        );
        assert_value(
            sqrt(z("3e-99", "4e-99")),
            "6.324555320e-50",
            "3.162277660e-50",
        );
        assert_value(sqrt(z("9e99", "0")), "9.486832981e49", "0");
        assert_value(ln(z("1e99", "1e99")), "228.3024978", "0.7853981634");
        assert_value(Ok(square(z("3e49", "4e49"))), "-7e98", "2.4e99");
        assert_result(Ok(square(z("1e50", "1e50"))), "0", "9.999999999e99", true);
        assert_result(
            Ok(mul(z("1e50", "1e50"), z("1e50", "-1e50"))),
            "9.999999999e99",
            "0",
            true,
        );
        // The imaginary component of a product can overflow while the real one is fine.
        assert_result(
            Ok(mul(z("1e50", "1e50"), z("1e50", "1e50"))),
            "0",
            "9.999999999e99",
            true,
        );
        assert_result(exp(z("231", "1")), "9.999999999e99", "9.999999999e99", true);
        assert_result(
            exp(z("1000", "2")),
            "-9.999999999e99",
            "9.999999999e99",
            true,
        );
        assert_value(exp(z("-800", "1")), "0", "0");
        assert_result(
            sin(z("1", "1000")),
            "9.999999999e99",
            "9.999999999e99",
            true,
        );
        assert_result(
            sin(z("1", "-1000")),
            "9.999999999e99",
            "-9.999999999e99",
            true,
        );
        assert_result(
            cosh(z("1000", "1")),
            "9.999999999e99",
            "9.999999999e99",
            true,
        );
        assert_result(sin(z("0", "1000")), "0", "9.999999999e99", true);
        // Beyond a few hundred the hyperbolic tangent is 1 with the sign of the real part,
        // and TAN of a large imaginary part is ±i.
        assert_value(tanh(z("1000", "1")), "1", "0");
        assert_value(tanh(z("-1000", "1")), "-1", "0");
        assert_value(tan(z("1", "1000")), "0", "1");
        assert_value(tan(z("1", "-1000")), "0", "-1");
        assert_result(
            power(z("1e50", "1e50"), z("10", "0")),
            "9.999999999e99",
            "9.999999999e99",
            true,
        );
        assert_value(power(z("1e-50", "1e-50"), z("10", "0")), "0", "0");
        assert_value(power(z("1e50", "1e50"), z("-10", "0")), "0", "0");
    }

    #[test]
    fn polar_and_rectangular_conversions() {
        let deg = AngleMode::Deg;
        // 3 + 4i is 5 at 53.13010235°.
        let polar = to_polar(z("3", "4"), deg).unwrap();
        assert_eq!(polar.value, z("5", "53.13010235"));
        // The angle is reduced exactly in its own unit: 180° gives exactly −r + 0i.
        assert_value(to_rect(z("2", "180"), deg), "-2", "0");
        assert_value(to_rect(z("1", "90"), deg), "0", "1");
        assert_value(to_rect(z("2", "-90"), deg), "0", "-2");
        assert_value(to_rect(z("2", "200"), AngleMode::Grad), "-2", "0");
        assert_value(to_rect(z("1", "100"), AngleMode::Grad), "0", "1");
        assert_value(
            to_rect(z("1", "1.570796327"), AngleMode::Rad),
            "-2.051033808e-10",
            "1",
        );
        assert_value(to_polar(z("-1", "0"), deg), "1", "180");
        assert_value(to_polar(z("-1", "0"), AngleMode::Grad), "1", "200");
        assert_value(to_polar(z("0", "-1"), deg), "1", "-90");
        assert_value(to_polar(z("-1", "0"), AngleMode::Rad), "1", "3.141592654");
    }

    #[test]
    fn dispatch_by_function() {
        let two_i = z("2", "1");
        for f in [
            MonadicFn::Int,
            MonadicFn::Frac,
            MonadicFn::Round,
            MonadicFn::Factorial,
            MonadicFn::ToHms,
            MonadicFn::ToHours,
            MonadicFn::ToRad,
            MonadicFn::ToDeg,
        ] {
            assert!(
                monadic(f, two_i).is_none(),
                "{f:?} ignores the imaginary part"
            );
        }
        assert!(dyadic(DyadicFn::Permutations, two_i, two_i).is_none());
        assert!(dyadic(DyadicFn::Combinations, two_i, two_i).is_none());
        assert_value(
            dyadic(DyadicFn::Power, z("2", "0"), z("3", "0")).unwrap(),
            "8",
            "0",
        );
        assert_value(monadic(MonadicFn::Sqrt, z("-9", "0")).unwrap(), "0", "3");
        assert_value(monadic(MonadicFn::Abs, z("3", "4")).unwrap(), "5", "0");
    }

    /// The identities of p. 62 hold between the implemented functions.
    #[test]
    fn handbook_identities() {
        for (re, im) in [
            ("0.3", "0.4"),
            ("-2", "3"),
            ("2.5", "-0.5"),
            ("0", "2"),
            ("-3", "0"),
        ] {
            let w = z(re, im);
            let i_times = |c: Complex| Complex::new(c.im.negated(), c.re);
            // SINH⁻¹ z = −i SIN⁻¹(iz) and TANH⁻¹ z = −i TAN⁻¹(iz).
            let s = asin(i_times(w)).unwrap().value;
            assert_eq!(asinh(w).unwrap().value, Complex::new(s.im, s.re.negated()));
            if let Ok(t) = atan(i_times(w)) {
                assert_eq!(
                    atanh(w).unwrap().value,
                    Complex::new(t.value.im, t.value.re.negated())
                );
            }
            // LOG z = LN z / LN 10 to within rounding.
            let (l, ln10) = (ln(w).unwrap().value, ln(z("10", "0")).unwrap().value);
            let lg = log10(w).unwrap().value;
            let close = |a: Real, b: f64| (a.to_f64() - b).abs() <= 1e-9 * (1.0 + b.abs());
            assert!(close(lg.re, l.re.to_f64() / ln10.re.to_f64()));
            assert!(close(lg.im, l.im.to_f64() / ln10.re.to_f64()));
        }
    }
}
