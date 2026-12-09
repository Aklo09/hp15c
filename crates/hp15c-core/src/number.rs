//! The calculator's 10-significant-digit decimal number.

use crate::error::Error;
use crate::invariant::Invariant;
use std::cmp::Ordering;
use std::fmt;

const MANTISSA_MIN: u64 = 1_000_000_000;
const MANTISSA_MAX: u64 = 9_999_999_999;
const EXPONENT_MAX: i16 = 99;
const EXPONENT_MIN: i16 = -99;

/// A decimal number of 10 significant digits, as held in an HP-15C register.
///
/// The value is `±mantissa × 10^(exponent − 9)`. The mantissa is `0` or lies in
/// `1_000_000_000..=9_999_999_999`, and the exponent lies in `-99..=99`. Zero is always
/// stored as positive with exponent 0, so equal values compare equal.
///
/// Arithmetic is exact in integer arithmetic and rounds half away from zero to 10
/// digits. A result above `9.999999999E99` clamps to that value and reports overflow;
/// a result below `1E-99` in magnitude becomes zero.
///
/// # Examples
///
/// ```
/// use hp15c_core::Real;
///
/// let two = Real::from_scaled(false, 2, 0);
/// let three = Real::from_scaled(false, 3, 0);
/// let two_thirds = two.divided_by(three).unwrap().value;
/// assert_eq!(two_thirds.to_string(), "6.666666667E-1");
/// // Rounding to 10 digits makes 2/3 × 3 exactly 2.
/// assert_eq!(two_thirds.times(three).value, two);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RealRepr"))]
pub struct Real {
    negative: bool,
    mantissa: u64,
    exponent: i16,
}

/// Unvalidated form of [`Real`] read by serde, checked by `TryFrom`.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct RealRepr {
    negative: bool,
    mantissa: u64,
    exponent: i16,
}

#[cfg(feature = "serde")]
impl TryFrom<RealRepr> for Real {
    type Error = String;

    fn try_from(r: RealRepr) -> Result<Self, String> {
        let valid = if r.mantissa == 0 {
            !r.negative && r.exponent == 0
        } else {
            (MANTISSA_MIN..=MANTISSA_MAX).contains(&r.mantissa)
                && (EXPONENT_MIN..=EXPONENT_MAX).contains(&r.exponent)
        };
        if valid {
            Ok(Real {
                negative: r.negative,
                mantissa: r.mantissa,
                exponent: r.exponent,
            })
        } else {
            Err("invalid Real: mantissa must be 0 or 10 digits, exponent -99..=99".to_owned())
        }
    }
}

/// The result of an arithmetic operation together with its overflow status.
///
/// `T` is `Real` for a single number; operations with several results use a tuple or
/// another type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arith<T = Real> {
    /// The rounded (and, on overflow, clamped) result.
    pub value: T,
    /// `true` if the exact result exceeded `9.999999999E99` in magnitude. The caller
    /// sets flag 9 in that case.
    pub overflow: bool,
}

fn pow10(n: u32) -> u128 {
    10u128.saturating_pow(n)
}

fn to_i32(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

fn digit_count(v: u128) -> u32 {
    v.checked_ilog10().map_or(0, |l| l + 1)
}

/// Integer square root (floor) of `n`, for `n < 2^124`.
fn isqrt(n: u128) -> u128 {
    let (mut lo, mut hi) = (0u128, 1u128 << 62);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

/// A product of two `Real`s as sign, exact 128-bit magnitude and decimal exponent.
fn exact_product(a: Real, b: Real) -> (bool, u128, i32) {
    if a.is_zero() || b.is_zero() {
        return (false, 0, 0);
    }
    (
        a.negative != b.negative,
        u128::from(a.mantissa) * u128::from(b.mantissa),
        i32::from(a.exponent) + i32::from(b.exponent) - 18,
    )
}

/// The exact value of `a·b + c·d` as sign, magnitude and decimal exponent.
///
/// Each product has at most 20 digits, so shifting one by up to 18 digits fits in 128
/// bits. A term further below the other is cut to that window; it can then only matter
/// for a rounding tie, so it is rounded away from the other term to keep the tie's
/// direction.
fn product_sum(a: Real, b: Real, c: Real, d: Real) -> (bool, u128, i32) {
    let (p, q) = (exact_product(a, b), exact_product(c, d));
    if p.1 == 0 {
        return q;
    }
    if q.1 == 0 {
        return p;
    }
    let (hi, lo) = if p.2 >= q.2 { (p, q) } else { (q, p) };
    let shift = u32::try_from(hi.2 - lo.2).or_invariant(u32::MAX);
    let opposite = hi.0 != lo.0;
    let (base, hi_mag, lo_mag) = if shift <= 18 {
        (lo.2, hi.1 * pow10(shift), lo.1)
    } else {
        let divisor = pow10(shift - 18);
        let mut cut = lo.1 / divisor;
        if opposite && lo.1 % divisor != 0 || cut == 0 {
            cut += 1;
        }
        (hi.2 - 18, hi.1 * pow10(18), cut)
    };
    if !opposite {
        (hi.0, hi_mag + lo_mag, base)
    } else if hi_mag >= lo_mag {
        (hi.0, hi_mag - lo_mag, base)
    } else {
        (lo.0, lo_mag - hi_mag, base)
    }
}

/// Rounds `mag × 10^exp10` to 10 digits, half away from zero.
fn normalize(negative: bool, mag: u128, exp10: i32) -> Arith {
    let ok = |value| Arith {
        value,
        overflow: false,
    };
    if mag == 0 {
        return ok(Real::ZERO);
    }
    let digits = digit_count(mag);
    let mut q = mag;
    let mut e10 = exp10;
    if digits > 10 {
        let drop = digits - 10;
        let p = pow10(drop);
        q = mag / p;
        let r = mag % p;
        if r >= p - r {
            q += 1;
        }
        e10 = e10.saturating_add(to_i32(drop));
        if q == u128::from(MANTISSA_MAX) + 1 {
            q = u128::from(MANTISSA_MIN);
            e10 = e10.saturating_add(1);
        }
    } else if digits < 10 {
        let up = 10 - digits;
        q = mag.saturating_mul(pow10(up));
        e10 = e10.saturating_sub(to_i32(up));
    }
    let e = e10.saturating_add(9);
    if e > i32::from(EXPONENT_MAX) {
        return Arith {
            value: Real {
                negative,
                mantissa: MANTISSA_MAX,
                exponent: EXPONENT_MAX,
            },
            overflow: true,
        };
    }
    if e < i32::from(EXPONENT_MIN) {
        return ok(Real::ZERO);
    }
    ok(Real {
        negative,
        mantissa: u64::try_from(q).or_invariant(MANTISSA_MAX),
        exponent: i16::try_from(e).or_invariant(0),
    })
}

impl Real {
    /// Zero.
    pub const ZERO: Real = Real {
        negative: false,
        mantissa: 0,
        exponent: 0,
    };

    /// One.
    pub const ONE: Real = Real {
        negative: false,
        mantissa: MANTISSA_MIN,
        exponent: 0,
    };

    /// Builds `±magnitude × 10^exp10`, rounded to 10 digits.
    ///
    /// Values above `9.999999999E99` clamp to it; values below `1E-99` become zero.
    /// Digit entry uses this to turn typed digits into a number.
    pub fn from_scaled(negative: bool, magnitude: u64, exp10: i32) -> Real {
        Real::from_scaled_checked(negative, magnitude, exp10).value
    }

    /// Like [`Real::from_scaled`], but also reports whether the value overflowed.
    pub fn from_scaled_checked(negative: bool, magnitude: u64, exp10: i32) -> Arith {
        normalize(negative, u128::from(magnitude), exp10)
    }

    /// Like [`Real::from_scaled_checked`] for a magnitude of up to 128 bits.
    ///
    /// Intermediate results of exact integer algorithms (products, quotients) use this
    /// to round once at the end.
    pub fn from_wide(negative: bool, magnitude: u128, exp10: i32) -> Arith {
        normalize(negative, magnitude, exp10)
    }

    /// Converts a binary float, rounding to 10 significant digits.
    ///
    /// Infinities clamp to `±9.999999999E99` with `overflow` set. Functions
    /// computed in `f64` can round back to a `Real` through here.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] for NaN.
    pub fn from_f64(x: f64) -> Result<Arith, Error> {
        if x.is_nan() {
            return Err(Error::ImproperMath);
        }
        if x == 0.0 {
            return Ok(Arith {
                value: Real::ZERO,
                overflow: false,
            });
        }
        let negative = x.is_sign_negative();
        if x.is_infinite() {
            return Ok(normalize(negative, 1, i32::MAX));
        }
        let text = format!("{:.9e}", x.abs());
        let (digits, exp) = text.split_once('e').ok_or(Error::ImproperMath)?;
        let mag: u128 = digits
            .replace('.', "")
            .parse()
            .map_err(|_| Error::ImproperMath)?;
        let exp: i32 = exp.parse().map_err(|_| Error::ImproperMath)?;
        Ok(normalize(negative, mag, exp - 9))
    }

    /// Converts to the nearest `f64`.
    pub fn to_f64(self) -> f64 {
        let text = format!(
            "{}{}e{}",
            if self.negative { "-" } else { "" },
            self.mantissa,
            i32::from(self.exponent) - 9
        );
        text.parse().or_invariant(0.0)
    }

    /// `true` for zero.
    pub fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    /// `true` for negative non-zero values.
    pub fn is_negative(self) -> bool {
        self.negative
    }

    /// The 10-digit mantissa as an integer (`0` or `1_000_000_000..=9_999_999_999`).
    pub fn mantissa(self) -> u64 {
        self.mantissa
    }

    /// The decimal exponent of the leading digit, in `-99..=99` (0 for zero).
    pub fn exponent(self) -> i16 {
        self.exponent
    }

    /// The 10 mantissa digits as text, for example `"6666666667"`. Zero gives ten zeros.
    pub fn digits(self) -> String {
        format!("{:010}", self.mantissa)
    }

    /// The magnitude.
    pub fn abs(self) -> Real {
        Real {
            negative: false,
            ..self
        }
    }

    /// The integer part, truncating toward zero: `-3.7` gives `-3`, `-0.5` gives `0`.
    pub fn trunc(self) -> Real {
        let e = i32::from(self.exponent);
        if self.is_zero() || e >= 9 {
            return self;
        }
        if e < 0 {
            return Real::ZERO;
        }
        let q = self.mantissa / 10u64.saturating_pow(u32::try_from(9 - e).or_invariant(0));
        Real::from_scaled(self.negative, q, 0)
    }

    /// The fractional part with the sign of `self`, exactly: `-3.7` gives `-0.7`.
    pub fn fract(self) -> Real {
        self.minus(self.trunc()).value
    }

    /// `true` if the value has no fractional part (zero counts).
    pub fn is_integer(self) -> bool {
        self.fract().is_zero()
    }

    /// The magnitude as an integer, if the value is an integer below `10^10`.
    ///
    /// Returns `None` for non-integers and for integers of 11 or more digits. The sign
    /// is ignored; check [`Real::is_negative`] separately.
    pub fn to_integer(self) -> Option<u64> {
        if !self.is_integer() || self.exponent > 9 {
            return None;
        }
        if self.is_zero() {
            return Some(0);
        }
        let shift = u32::try_from(9 - i32::from(self.exponent)).ok()?;
        Some(self.mantissa / 10u64.saturating_pow(shift))
    }

    /// The value with its sign flipped. Zero stays zero.
    pub fn negated(self) -> Real {
        if self.is_zero() {
            self
        } else {
            Real {
                negative: !self.negative,
                ..self
            }
        }
    }

    /// The next larger 10-digit number: the one more unit in the 10th significant digit,
    /// or `1E-99` for zero and zero for `-1E-99`. `None` for `9.999999999E99`, which has
    /// no larger number.
    ///
    /// ```
    /// use hp15c_core::Real;
    /// let nine = Real::from_scaled(false, 9_999_999_999, -9);
    /// assert_eq!(nine.next_up().unwrap().to_string(), "1.000000000E1");
    /// ```
    pub fn next_up(self) -> Option<Real> {
        if self.negative {
            Some(self.next_toward_zero())
        } else {
            self.next_away_from_zero()
        }
    }

    /// The next smaller 10-digit number; see [`Real::next_up`]. `None` for
    /// `-9.999999999E99`.
    pub fn next_down(self) -> Option<Real> {
        if self.negative {
            self.next_away_from_zero()
        } else if self.is_zero() {
            Some(Real {
                negative: true,
                mantissa: MANTISSA_MIN,
                exponent: EXPONENT_MIN,
            })
        } else {
            Some(self.next_toward_zero())
        }
    }

    /// The neighbor of a non-zero number that is closer to zero, or zero for `±1E-99`.
    /// Zero gives zero.
    fn next_toward_zero(self) -> Real {
        if self.is_zero() {
            return self;
        }
        if self.mantissa > MANTISSA_MIN {
            return Real {
                mantissa: self.mantissa - 1,
                ..self
            };
        }
        if self.exponent > EXPONENT_MIN {
            Real {
                mantissa: MANTISSA_MAX,
                exponent: self.exponent - 1,
                ..self
            }
        } else {
            Real::ZERO
        }
    }

    /// The neighbor that is farther from zero (`1E-99` for zero, with the sign of
    /// `self`), or `None` at `±9.999999999E99`.
    fn next_away_from_zero(self) -> Option<Real> {
        if self.is_zero() {
            return Some(Real {
                negative: false,
                mantissa: MANTISSA_MIN,
                exponent: EXPONENT_MIN,
            });
        }
        if self.mantissa < MANTISSA_MAX {
            return Some(Real {
                mantissa: self.mantissa + 1,
                ..self
            });
        }
        (self.exponent < EXPONENT_MAX).then_some(Real {
            mantissa: MANTISSA_MIN,
            exponent: self.exponent + 1,
            ..self
        })
    }

    /// Returns `self + other`.
    pub fn plus(self, other: Real) -> Arith {
        let done = |value| Arith {
            value,
            overflow: false,
        };
        if self.is_zero() {
            return done(other);
        }
        if other.is_zero() {
            return done(self);
        }
        let (big, small) = if self.exponent >= other.exponent {
            (self, other)
        } else {
            (other, self)
        };
        let diff = u32::try_from(i32::from(big.exponent) - i32::from(small.exponent))
            .or_invariant(u32::MAX);
        if diff > 25 {
            // `small` is far below half a unit in the last place of `big`.
            return done(big);
        }
        let a = u128::from(big.mantissa) * pow10(diff);
        let b = u128::from(small.mantissa);
        let exp10 = i32::from(small.exponent) - 9;
        if big.negative == small.negative {
            normalize(big.negative, a + b, exp10)
        } else if a >= b {
            normalize(big.negative, a - b, exp10)
        } else {
            normalize(small.negative, b - a, exp10)
        }
    }

    /// Returns `self − other`.
    pub fn minus(self, other: Real) -> Arith {
        self.plus(other.negated())
    }

    /// Returns `self × other`.
    pub fn times(self, other: Real) -> Arith {
        if self.is_zero() || other.is_zero() {
            return Arith {
                value: Real::ZERO,
                overflow: false,
            };
        }
        let mag = u128::from(self.mantissa) * u128::from(other.mantissa);
        let exp10 = i32::from(self.exponent) + i32::from(other.exponent) - 18;
        normalize(self.negative != other.negative, mag, exp10)
    }

    /// Returns `a·b + c·d`, formed exactly and rounded once to 10 digits.
    ///
    /// Complex multiplication and the complex functions use this so that a cancellation
    /// such as `ac − bd` loses no digits before the rounding. A product more than 18
    /// digits below the other is used only to settle a tie.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let r = |n: u64| Real::from_scaled(false, n, 0);
    /// // (1 + 2i)(3 + 4i) has real part 1·3 − 2·4.
    /// let re = Real::sum_of_products(r(1), r(3), r(2).negated(), r(4));
    /// assert_eq!(re.value, r(5).negated());
    /// ```
    pub fn sum_of_products(a: Real, b: Real, c: Real, d: Real) -> Arith {
        let (negative, magnitude, exp10) = product_sum(a, b, c, d);
        normalize(negative, magnitude, exp10)
    }

    /// Returns `a·b + c·d` as the `f64` nearest to the exact value.
    ///
    /// The sum is formed exactly first, so unlike `a.to_f64() * b.to_f64() + …` it does
    /// not lose digits to cancellation. Used by the complex functions for squared
    /// magnitudes and numerators.
    pub fn sum_of_products_f64(a: Real, b: Real, c: Real, d: Real) -> f64 {
        let (negative, magnitude, exp10) = product_sum(a, b, c, d);
        let value: f64 = format!("{magnitude}e{exp10}").parse().or_invariant(0.0);
        if negative { -value } else { value }
    }

    /// Returns `self ÷ other`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] (Error 0) if `other` is zero.
    pub fn divided_by(self, other: Real) -> Result<Arith, Error> {
        if other.is_zero() {
            return Err(Error::ImproperMath);
        }
        if self.is_zero() {
            return Ok(Arith {
                value: Real::ZERO,
                overflow: false,
            });
        }
        let mag = u128::from(self.mantissa) * pow10(12) / u128::from(other.mantissa);
        let exp10 = i32::from(self.exponent) - i32::from(other.exponent) - 12;
        Ok(normalize(self.negative != other.negative, mag, exp10))
    }

    /// Returns the square root.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] (Error 0) for a negative value.
    pub fn sqrt(self) -> Result<Real, Error> {
        if self.negative {
            return Err(Error::ImproperMath);
        }
        if self.is_zero() {
            return Ok(Real::ZERO);
        }
        let mut m = u128::from(self.mantissa);
        let mut e10 = i32::from(self.exponent) - 9;
        if e10.rem_euclid(2) == 1 {
            m *= 10;
            e10 -= 1;
        }
        m *= pow10(20);
        e10 -= 20;
        Ok(normalize(false, isqrt(m), e10.div_euclid(2)).value)
    }

    /// Rounds to `sig` significant digits (clamped to 1..=10), half away from zero.
    ///
    /// Returns the digits as an integer with exactly `sig` digits, and the exponent of
    /// the leading digit. A carry such as 9.99 to 10.0 raises the exponent. Zero gives
    /// `Some((0, 0))`.
    ///
    /// Returns `None` when the carry would pass `E99`, because the rounded value is not
    /// a number. The display then shows the digits unrounded and RND leaves the value
    /// unchanged.
    pub fn round_sig(self, sig: u32) -> Option<(u64, i32)> {
        if self.is_zero() {
            return Some((0, 0));
        }
        let sig = sig.clamp(1, 10);
        let p = 10u64.saturating_pow(10 - sig);
        let mut q = self.mantissa / p;
        let r = self.mantissa % p;
        if r >= p - r {
            q += 1;
        }
        let mut e = i32::from(self.exponent);
        let top = 10u64.saturating_pow(sig);
        if q == top {
            q = top / 10;
            e += 1;
            if e > i32::from(EXPONENT_MAX) {
                return None;
            }
        }
        Some((q, e))
    }

    /// Rounds the magnitude to `decimals` places and returns it as an integer, that is
    /// `round(|x| × 10^decimals)`, half away from zero.
    ///
    /// Returns `None` when the integer would not fit in 128 bits (a very large value).
    pub fn round_to_decimals(self, decimals: u32) -> Option<u128> {
        let shift = i32::from(self.exponent) - 9 + to_i32(decimals);
        let m = u128::from(self.mantissa);
        if shift >= 0 {
            m.checked_mul(pow10(u32::try_from(shift).ok()?))
        } else {
            let p = pow10(u32::try_from(-shift).ok()?);
            let q = m / p;
            let r = m % p;
            Some(if r >= p - r { q + 1 } else { q })
        }
    }
}

impl Ord for Real {
    /// Orders by numeric value.
    fn cmp(&self, other: &Real) -> Ordering {
        let rank = |r: &Real| match (r.is_zero(), r.negative) {
            (true, _) => 0,
            (false, false) => 1,
            (false, true) => -1,
        };
        let (a, b) = (rank(self), rank(other));
        if a != b || a == 0 {
            return a.cmp(&b);
        }
        let magnitude = (self.exponent, self.mantissa).cmp(&(other.exponent, other.mantissa));
        if self.negative {
            magnitude.reverse()
        } else {
            magnitude
        }
    }
}

impl PartialOrd for Real {
    fn partial_cmp(&self, other: &Real) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Real {
    /// Formats as `-1.234567890E5`: all 10 digits, with no grouping or rounding.
    /// Zero formats as `0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return write!(f, "0");
        }
        let d = self.digits();
        let (head, tail) = d.split_at(1);
        write!(
            f,
            "{}{}.{}E{}",
            if self.negative { "-" } else { "" },
            head,
            tail,
            self.exponent
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(neg: bool, mag: u64, exp10: i32) -> Real {
        Real::from_scaled(neg, mag, exp10)
    }

    #[test]
    fn neighbors_step_one_unit_in_the_tenth_digit() {
        let one = r(false, 1, 0);
        assert_eq!(one.next_up(), Some(r(false, 1_000_000_001, -9)));
        assert_eq!(one.next_down(), Some(r(false, 9_999_999_999, -10)));
        // Carries across a power of ten, in both signs.
        let nine = r(false, 9_999_999_999, -9);
        assert_eq!(nine.next_up(), Some(r(false, 10, 0)));
        assert_eq!(r(false, 10, 0).next_down(), Some(nine));
        assert_eq!(nine.negated().next_down(), Some(r(true, 10, 0)));
        assert_eq!(r(true, 10, 0).next_up(), Some(nine.negated()));
        // Around zero.
        let tiny = r(false, 1, -99);
        assert_eq!(Real::ZERO.next_up(), Some(tiny));
        assert_eq!(Real::ZERO.next_down(), Some(tiny.negated()));
        assert_eq!(tiny.next_down(), Some(Real::ZERO));
        assert_eq!(tiny.negated().next_up(), Some(Real::ZERO));
        // The ends of the range.
        let max = r(false, 9_999_999_999, 90);
        assert_eq!(max.next_up(), None);
        assert_eq!(max.negated().next_down(), None);
        assert!(max.next_down().is_some_and(|d| d < max));
    }

    #[test]
    fn neighbors_are_adjacent_in_order() {
        for x in [
            r(false, 123, -2),
            r(true, 5, 40),
            r(false, 1, -99),
            r(true, 1, 99),
        ] {
            let up = x.next_up().unwrap();
            assert!(up > x);
            assert_eq!(up.next_down(), Some(x));
        }
    }

    #[test]
    fn normalizes_zero() {
        assert_eq!(r(true, 0, 5), Real::ZERO);
        assert!(!Real::ZERO.negated().is_negative());
    }

    #[test]
    fn add_and_sub() {
        assert_eq!(r(false, 2, 0).plus(r(false, 3, 0)).value, r(false, 5, 0));
        assert_eq!(r(false, 2, 0).minus(r(false, 3, 0)).value, r(true, 1, 0));
        assert_eq!(r(false, 5, 0).minus(r(false, 5, 0)).value, Real::ZERO);
        assert_eq!(
            r(false, 1, 50).plus(r(false, 1, -50)).value,
            r(false, 1, 50)
        );
        // 1 - 1E-12 rounds back to 1.
        assert_eq!(r(false, 1, 0).minus(r(false, 1, -12)).value, r(false, 1, 0));
    }

    #[test]
    fn mul_div_round() {
        let third = r(false, 1, 0).divided_by(r(false, 3, 0)).unwrap().value;
        assert_eq!(third.mantissa(), 3_333_333_333);
        assert_eq!(third.exponent(), -1);
        let two_thirds = r(false, 2, 0).divided_by(r(false, 3, 0)).unwrap().value;
        assert_eq!(two_thirds.digits(), "6666666667");
        assert_eq!(two_thirds.times(r(false, 3, 0)).value, r(false, 2, 0));
        assert_eq!(r(true, 6, 0).times(r(false, 7, 0)).value, r(true, 42, 0));
    }

    #[test]
    fn divide_by_zero() {
        assert_eq!(
            r(false, 1, 0).divided_by(Real::ZERO),
            Err(Error::ImproperMath)
        );
    }

    #[test]
    fn overflow_clamps() {
        let big = r(false, 1, 99);
        let res = big.times(big);
        assert!(res.overflow);
        assert_eq!(res.value.mantissa(), 9_999_999_999);
        assert_eq!(res.value.exponent(), 99);
        let neg = big.negated().times(big);
        assert!(neg.overflow && neg.value.is_negative());
    }

    #[test]
    fn underflow_to_zero() {
        let res = r(false, 1, -99).times(r(false, 1, -1));
        assert!(!res.overflow);
        assert_eq!(res.value, Real::ZERO);
        assert_eq!(r(false, 1, -99).exponent(), -99);
    }

    #[test]
    fn square_root() {
        assert_eq!(r(false, 16, 0).sqrt().unwrap(), r(false, 4, 0));
        assert_eq!(r(false, 2, 0).sqrt().unwrap().digits(), "1414213562");
        assert_eq!(r(false, 1, -4).sqrt().unwrap(), r(false, 1, -2));
        assert_eq!(r(false, 1, 99).sqrt().unwrap().exponent(), 49);
        assert_eq!(r(true, 4, 0).sqrt(), Err(Error::ImproperMath));
        assert_eq!(Real::ZERO.sqrt().unwrap(), Real::ZERO);
    }

    #[test]
    fn f64_round_trip() {
        let x = Real::from_f64(std::f64::consts::PI).unwrap();
        assert_eq!(x.value.digits(), "3141592654");
        assert_eq!(x.value.to_f64().to_string(), "3.141592654");
        assert!(Real::from_f64(f64::INFINITY).unwrap().overflow);
        assert_eq!(Real::from_f64(-0.0).unwrap().value, Real::ZERO);
        assert_eq!(Real::from_f64(f64::NAN), Err(Error::ImproperMath));
        assert_eq!(Real::from_f64(1e-120).unwrap().value, Real::ZERO);
    }

    #[test]
    fn rounding_helpers() {
        let x = r(false, 9_999_999_999, -5); // 99999.99999
        assert_eq!(x.round_sig(3), Some((100, 5)));
        assert_eq!(x.round_to_decimals(2), Some(10_000_000));
        let y = r(false, 25, -1); // 2.5
        assert_eq!(y.round_to_decimals(0), Some(3));
        assert_eq!(r(false, 4, -5).round_to_decimals(4), Some(0));
        // No carry past E99 here, but 9.99996E99 to four digits would carry.
        assert_eq!(
            r(false, 9_999_999_999, 99).round_sig(10),
            Some((9_999_999_999, 99))
        );
        assert_eq!(r(false, 9_999_999_999, 99).round_sig(4), None);
        assert_eq!(r(false, 999_996, 94).round_sig(5), None);
        assert_eq!(r(false, 999_994, 94).round_sig(5), Some((99_999, 99)));
        assert_eq!(Real::ZERO.round_sig(4), Some((0, 0)));
    }

    #[test]
    fn integer_helpers() {
        let x = r(true, 37, -1); // -3.7
        assert_eq!(x.trunc(), r(true, 3, 0));
        assert_eq!(x.fract(), r(true, 7, -1));
        assert_eq!(r(true, 5, -1).trunc(), Real::ZERO);
        assert_eq!(r(false, 12, 20).trunc(), r(false, 12, 20));
        assert!(r(false, 4, 0).is_integer() && !x.is_integer());
        assert_eq!(r(true, 42, 0).to_integer(), Some(42));
        assert_eq!(r(false, 9_999_999_999, 0).to_integer(), Some(9_999_999_999));
        assert_eq!(r(false, 1, 10).to_integer(), None);
        assert_eq!(x.to_integer(), None);
        assert_eq!(Real::ZERO.to_integer(), Some(0));
        assert_eq!(x.abs(), r(false, 37, -1));
    }

    #[test]
    fn ordering() {
        let vals = [
            r(true, 2, 0),
            r(true, 1, -5),
            Real::ZERO,
            r(false, 1, -5),
            r(false, 2, 0),
        ];
        for (i, a) in vals.iter().enumerate() {
            for (j, b) in vals.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{a} vs {b}");
            }
        }
    }

    #[test]
    fn sum_of_products_is_exact_before_rounding() {
        let sp = |a: Real, b: Real, c: Real, d: Real| Real::sum_of_products(a, b, c, d);
        let n = |v: u64, e: i32| r(false, v, e);
        assert_eq!(
            sp(n(1, 0), n(3, 0), r(true, 2, 0), n(4, 0)).value,
            r(true, 5, 0)
        );
        // 1.234567891² − 1.234567890 × 1.234567892 = 1E-18 exactly: no digit is lost to the
        // cancellation, and the result is a power of ten.
        let (a, b, c) = (
            n(1_234_567_891, -9),
            n(1_234_567_890, -9),
            n(1_234_567_892, -9),
        );
        let diff = sp(a, a, c.negated(), b);
        assert_eq!(diff.value, n(1, -18));
        assert_eq!(Real::sum_of_products_f64(a, a, c.negated(), b), 1e-18);
        // The same product and an exact zero.
        assert_eq!(sp(a, b, a.negated(), b).value, Real::ZERO);
        assert_eq!(sp(Real::ZERO, a, Real::ZERO, b).value, Real::ZERO);
        // One zero product leaves the other, rounded once: 1.5 × 1.5 = 2.25.
        assert_eq!(sp(n(15, -1), n(15, -1), Real::ZERO, a).value, n(225, -2));
        // 1.000000001 × 1.5 = 1.5000000015 is a tie. A term 30 digits down settles it:
        // adding 1E-30 rounds up, subtracting it rounds down.
        let (m, k) = (n(1_000_000_001, -9), n(15, -1));
        let tiny = n(1, -15);
        assert_eq!(sp(m, k, tiny, tiny).value, n(1_500_000_002, -9));
        assert_eq!(sp(m, k, tiny.negated(), tiny).value, n(1_500_000_001, -9));
        assert_eq!(sp(m, k, Real::ZERO, tiny).value, n(1_500_000_002, -9));
        // Overflow clamps and reports it.
        let big = n(9_999_999_999, 90);
        let over = sp(big, big, big, big);
        assert!(over.overflow);
        assert_eq!(over.value, n(9_999_999_999, 90));
        // A product far below the representable range vanishes.
        assert_eq!(sp(n(1, -60), n(1, -60), Real::ZERO, a).value, Real::ZERO);
    }

    #[test]
    fn display() {
        assert_eq!(r(true, 12345, 0).to_string(), "-1.234500000E4");
        assert_eq!(Real::ZERO.to_string(), "0");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_validates() {
        let ok: Real =
            serde_json::from_str(r#"{"negative":true,"mantissa":1234567890,"exponent":5}"#)
                .unwrap();
        assert_eq!(ok, r(true, 1234567890, -4));
        let json = serde_json::to_string(&ok).unwrap();
        assert_eq!(serde_json::from_str::<Real>(&json).unwrap(), ok);
        for bad in [
            r#"{"negative":false,"mantissa":5,"exponent":0}"#,
            r#"{"negative":false,"mantissa":1234567890,"exponent":100}"#,
            r#"{"negative":false,"mantissa":1234567890,"exponent":-100}"#,
            r#"{"negative":false,"mantissa":99999999999,"exponent":0}"#,
            r#"{"negative":true,"mantissa":0,"exponent":0}"#,
        ] {
            assert!(serde_json::from_str::<Real>(bad).is_err(), "{bad}");
        }
    }
}
