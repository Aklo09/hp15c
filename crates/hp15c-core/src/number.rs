//! The calculator's 10-significant-digit decimal number.

use crate::error::Error;
use crate::invariant::Invariant;
use std::cmp::Ordering;
use std::fmt;
use std::ops::Neg;
use std::str::FromStr;
use thiserror::Error as ThisError;

const MANTISSA_MIN: u64 = 1_000_000_000;
const MANTISSA_MAX: u64 = 9_999_999_999;
const EXPONENT_MAX: i16 = 99;
const EXPONENT_MIN: i16 = -99;

/// A decimal number of 10 significant digits, as held in an HP-15C register.
///
/// A number is zero or `±d.ddddddddd × 10^e`, where the first digit is not 0 and the
/// exponent `e` lies in `-99..=99`. There is one zero, which is positive and is the
/// default, and there are no infinities or NaN. Each number has a single representation,
/// so `==` compares numeric values.
///
/// # Creating a value
///
/// - From a `u8`, `u16` or `u32` with `From`, which is exact.
/// - From text with [`str::parse`], which accepts forms such as `-1.5e3`.
/// - From an integer and a power of ten with [`Real::from_scaled`].
/// - From an `f64` with [`Real::from_f64`].
///
/// # Rounding and range
///
/// The arithmetic methods work on exact values and round the result once, to 10 digits,
/// with ties going away from zero. After rounding:
///
/// - a magnitude above `9.999999999E99` becomes `9.999999999E99`, and [`Arith::overflow`]
///   reports it;
/// - a magnitude below `1E-99` becomes zero, which is not reported.
///
/// With the `serde` feature, deserializing fails for a mantissa or exponent outside these
/// ranges.
///
/// # Examples
///
/// ```
/// use hp15c_core::Real;
///
/// let two = Real::from(2_u8);
/// let three = Real::from(3_u8);
/// let two_thirds = two.divided_by(three)?.value;
/// assert_eq!(two_thirds.to_string(), "6.666666667E-1");
/// // 2/3 × 3 is 2.0000000001 before rounding, and exactly 2 after it.
/// assert_eq!(two_thirds.times(three).value, two);
/// # Ok::<(), hp15c_core::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

/// The result of an arithmetic operation, with a flag that reports overflow.
///
/// `T` is [`Real`] for a single number. Operations with several results use a pair or a
/// type such as [`Complex`](crate::math::complex::Complex), with one flag for all of
/// them.
///
/// # Combining results
///
/// [`Arith::exact`] wraps a value that did not overflow. [`map`](Arith::map) changes the
/// value and keeps the flag, while [`zip`](Arith::zip) and
/// [`and_then`](Arith::and_then) combine two results and set the flag if either was set.
/// Collecting an iterator of `Arith<T>` gives an `Arith<Vec<T>>` that overflows if any
/// element does.
///
/// # Examples
///
/// ```
/// use hp15c_core::Real;
///
/// let x: Real = "5e99".parse()?;
/// let sum = x.plus(x);
/// assert!(sum.overflow);
/// assert_eq!(sum.value, "9.999999999e99".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arith<T = Real> {
    /// The rounded result. On overflow, the part that is too large is `±9.999999999E99`.
    pub value: T,
    /// `true` if a result was above `9.999999999E99` in magnitude after rounding.
    ///
    /// [`Calculator`](crate::Calculator) sets flag 9 in that case, which makes the
    /// display blink.
    pub overflow: bool,
}

impl<T> Arith<T> {
    /// Wraps a value that did not overflow.
    ///
    /// Use it for a result that needs no rounding, such as an absolute value or a
    /// negation, so that it combines with rounded results.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Arith, Real};
    ///
    /// let big: Real = "5e99".parse()?;
    /// // |−5E99| cannot overflow; the sum next to it does, and the pair reports it.
    /// let pair = Arith::exact((-big).abs()).zip(big.plus(big));
    /// assert_eq!(pair.value.0, big);
    /// assert!(pair.overflow);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub const fn exact(value: T) -> Self {
        Arith {
            value,
            overflow: false,
        }
    }

    /// Returns the result with `overflow` also set if `extra` is `true`.
    pub(crate) fn or_overflow(self, extra: bool) -> Self {
        Arith {
            value: self.value,
            overflow: self.overflow || extra,
        }
    }

    /// Applies `f` to the value and keeps the overflow flag.
    ///
    /// `f` sees only the value, so it cannot add an overflow of its own. Use
    /// [`and_then`](Self::and_then) when `f` returns an [`Arith`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let big: Real = "5e99".parse()?;
    /// // The flag of `big + big` survives the conversion to text.
    /// let text = big.plus(big).map(|v| v.to_string());
    /// assert_eq!(text.value, "9.999999999E99");
    /// assert!(text.overflow);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Arith<U> {
        Arith {
            value: f(self.value),
            overflow: self.overflow,
        }
    }

    /// Pairs two results into one that overflows if either does.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let big: Real = "5e99".parse()?;
    /// let one = Real::from(1_u8);
    /// let pair = one.plus(one).zip(big.plus(big));
    /// assert_eq!(pair.value.0, Real::from(2_u8));
    /// // Only the second sum overflowed, and the pair reports it.
    /// assert!(pair.overflow);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn zip<U>(self, other: Arith<U>) -> Arith<(T, U)> {
        Arith {
            value: (self.value, other.value),
            overflow: self.overflow || other.overflow,
        }
    }

    /// Feeds the value to `f` and combines the overflow flags of both steps.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let big: Real = "9e99".parse()?;
    /// // `big + big` overflows. Subtracting `big` from the clamped sum does not, but the
    /// // flag of the first step stays.
    /// let rest = big.plus(big).and_then(|sum| sum.minus(big));
    /// assert_eq!(rest.value, "9.99999999e98".parse()?);
    /// assert!(rest.overflow);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn and_then<U>(self, f: impl FnOnce(T) -> Arith<U>) -> Arith<U> {
        let next = f(self.value);
        Arith {
            value: next.value,
            overflow: self.overflow || next.overflow,
        }
    }
}

/// Collects results into one that overflows if any of them does.
///
/// With [`Result`], `iter.map(f).collect::<Result<Arith<Vec<_>>, _>>()` stops at the first
/// `Err`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Arith, Real};
///
/// let big: Real = "5e99".parse()?;
/// let one = Real::from(1_u8);
/// let all: Arith<Vec<Real>> = [one.plus(one), big.plus(big)].into_iter().collect();
/// assert_eq!(all.value.len(), 2);
/// assert!(all.overflow);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
impl<T> FromIterator<Arith<T>> for Arith<Vec<T>> {
    fn from_iter<I: IntoIterator<Item = Arith<T>>>(iter: I) -> Self {
        let mut flag = OverflowFlag::new();
        let value = iter.into_iter().map(|a| flag.take(a)).collect();
        flag.finish(value)
    }
}

/// Accumulates the overflow flags of several results into one.
///
/// [`take`](Self::take) unwraps each result and remembers its flag, and
/// [`finish`](Self::finish) wraps the final value with the combined flag.
// Not `Copy`: a copy taken by a closure or a binding would record flags that the
// original never sees.
#[derive(Debug, Default)]
pub(crate) struct OverflowFlag(bool);

impl OverflowFlag {
    /// Creates an accumulator with no overflow.
    pub(crate) const fn new() -> Self {
        OverflowFlag(false)
    }

    /// Returns the value of `a` and records its overflow flag.
    pub(crate) fn take<T>(&mut self, a: Arith<T>) -> T {
        self.0 |= a.overflow;
        a.value
    }

    /// Wraps `value` with the flag recorded so far.
    pub(crate) fn finish<T>(self, value: T) -> Arith<T> {
        Arith {
            value,
            overflow: self.0,
        }
    }
}

/// Returns 10ⁿ, or the largest `u128` when it does not fit.
pub(crate) fn pow10(n: u32) -> u128 {
    10u128.saturating_pow(n)
}

fn to_i32(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

/// Returns the number of decimal digits of `v`, which is 0 for 0.
pub(crate) fn digit_count(v: u128) -> u32 {
    v.checked_ilog10().map_or(0, |l| l + 1)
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
    let shift = hi.2.abs_diff(lo.2);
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
    if mag == 0 {
        return Arith::exact(Real::ZERO);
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
        return Arith::exact(Real::ZERO);
    }
    Arith::exact(Real {
        negative,
        mantissa: u64::try_from(q).or_invariant(MANTISSA_MAX),
        exponent: i16::try_from(e).or_invariant(0),
    })
}

impl Default for Real {
    /// Returns [`Real::ZERO`].
    fn default() -> Real {
        Real::ZERO
    }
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

    /// One half.
    pub const HALF: Real = Real {
        negative: false,
        mantissa: 5_000_000_000,
        exponent: -1,
    };

    /// Builds a number from a 10-digit mantissa and the exponent of its first digit.
    ///
    /// For constants only: nothing is checked, so the mantissa must be 0 or from
    /// `1_000_000_000` to `9_999_999_999` and the exponent must be in range.
    pub(crate) const fn from_parts(mantissa: u64, exponent: i16) -> Real {
        Real {
            negative: false,
            mantissa,
            exponent,
        }
    }

    /// The largest number, `9.999999999E99`.
    ///
    /// A result above the range clamps to this value, or to its negative (see
    /// [`Arith::overflow`]).
    pub const MAX: Real = Real {
        negative: false,
        mantissa: MANTISSA_MAX,
        exponent: EXPONENT_MAX,
    };

    /// Creates the number `magnitude × 10^exp10`, rounded to 10 digits.
    ///
    /// A result above `9.999999999E99` becomes `9.999999999E99` without notice. Use
    /// [`Real::overflowing_from_scaled`] to detect that. A result below `1E-99` becomes
    /// zero. For a negative number, negate the result.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// assert_eq!(-Real::from_scaled(25, -2), "-0.25".parse()?);
    /// // The 11th digit is rounded away.
    /// assert_eq!(Real::from_scaled(12_345_678_905, 0), "12345678910".parse()?);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn from_scaled(magnitude: u64, exp10: i32) -> Real {
        Real::overflowing_from_scaled(magnitude, exp10).value
    }

    /// Creates the number `magnitude × 10^exp10` and reports whether it overflowed.
    ///
    /// The value is the one that [`Real::from_scaled`] returns. For a negative number,
    /// negate the value; the overflow flag is the same.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// assert!(!Real::overflowing_from_scaled(1, 99).overflow);
    /// assert!(Real::overflowing_from_scaled(1, 100).overflow);
    /// ```
    pub fn overflowing_from_scaled(magnitude: u64, exp10: i32) -> Arith {
        normalize(false, u128::from(magnitude), exp10)
    }

    /// Like [`Real::overflowing_from_scaled`] for a magnitude of up to 128 bits.
    ///
    /// Intermediate results of exact integer algorithms (products, quotients) use this
    /// to round once at the end.
    pub(crate) fn from_wide(negative: bool, magnitude: u128, exp10: i32) -> Arith {
        normalize(negative, magnitude, exp10)
    }

    /// Returns the square root of `magnitude × 10^exp10`, rounded once to 10 digits from
    /// the exact root.
    ///
    /// `magnitude` may have at most 17 digits, so that it still fits after the scaling
    /// by 10²⁰ and an odd exponent. A magnitude of 0 gives 0.
    pub(crate) fn sqrt_of_wide(mut magnitude: u128, mut exp10: i32) -> Arith {
        if exp10.rem_euclid(2) == 1 {
            magnitude *= 10;
            exp10 -= 1;
        }
        magnitude *= pow10(20);
        exp10 -= 20;
        normalize(false, magnitude.isqrt(), exp10.div_euclid(2))
    }

    /// Converts a binary floating-point number, rounding it to 10 significant digits.
    ///
    /// It rounds the shortest decimal number that reads back as `x`, the one that `{x}`
    /// prints, with ties going away from zero. So the result is the same as from parsing
    /// that text.
    ///
    /// An infinity or a magnitude that is too large gives `±9.999999999E99` with
    /// [`Arith::overflow`] set. A magnitude below `1E-99` gives zero, and so does `-0.0`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] if `x` is NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Error, Real};
    ///
    /// // The binary sum is 0.30000000000000004.
    /// assert_eq!(Real::from_f64(0.1 + 0.2)?.value, Real::from_scaled(3, -1));
    /// // A tie: the 11th digit is a 5 and nothing follows it.
    /// assert_eq!(Real::from_f64(1_000_000_000.5)?.value.to_string(), "1.000000001E9");
    /// assert!(Real::from_f64(f64::INFINITY)?.overflow);
    /// assert_eq!(Real::from_f64(f64::NAN), Err(Error::ImproperMath));
    /// # Ok::<(), Error>(())
    /// ```
    pub fn from_f64(x: f64) -> Result<Arith, Error> {
        Real::from_f64_text(x, &format!("{:e}", x.abs()))
    }

    /// Converts `x` as [`Real::from_f64`] does, but rounds an exact tie to an even 10th
    /// digit.
    pub(crate) fn from_f64_ties_even(x: f64) -> Result<Arith, Error> {
        Real::from_f64_text(x, &format!("{:.9e}", x.abs()))
    }

    /// Converts `x`, whose magnitude `text` gives in the form `d.ddde±n`, rounding the text
    /// half away from zero.
    fn from_f64_text(x: f64, text: &str) -> Result<Arith, Error> {
        if x.is_nan() {
            return Err(Error::ImproperMath);
        }
        let negative = x.is_sign_negative();
        if x.is_infinite() {
            return Ok(normalize(negative, 1, i32::MAX));
        }
        let (digits, exp) = text.split_once('e').ok_or(Error::ImproperMath)?;
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let mag: u128 = format!("{whole}{fraction}")
            .parse()
            .map_err(|_| Error::ImproperMath)?;
        let exp: i32 = exp.parse().map_err(|_| Error::ImproperMath)?;
        let decimals = i32::try_from(fraction.len()).map_err(|_| Error::ImproperMath)?;
        Ok(normalize(negative, mag, exp - decimals))
    }

    /// Returns the `f64` nearest to this number.
    ///
    /// Most decimal fractions have no exact binary form, so the result can differ from
    /// this number after about 16 digits. Converting it back with [`Real::from_f64`]
    /// gives the same number again.
    pub fn to_f64(self) -> f64 {
        let text = format!(
            "{}{}e{}",
            if self.negative { "-" } else { "" },
            self.mantissa,
            i32::from(self.exponent) - 9
        );
        text.parse().or_invariant(0.0)
    }

    /// Returns `true` if the number is zero.
    pub fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    /// Returns `true` if the number is less than zero.
    pub fn is_negative(self) -> bool {
        self.negative
    }

    /// Returns the 10 digits of the number as an integer, without sign or exponent.
    ///
    /// The number is `±mantissa × 10^(exponent − 9)`. The result lies in
    /// `1_000_000_000..=9_999_999_999`, or is 0 for zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let x: Real = "-0.025".parse()?;
    /// assert_eq!(x.mantissa(), 2_500_000_000);
    /// assert_eq!(x.exponent(), -2);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn mantissa(self) -> u64 {
        self.mantissa
    }

    /// Returns the power of ten of the first digit, as in scientific notation.
    ///
    /// The result lies in `-99..=99`, and is 0 for zero. See [`Real::mantissa`] for an
    /// example.
    pub fn exponent(self) -> i16 {
        self.exponent
    }

    /// Returns the 10 digits of the number as text, without sign or exponent.
    ///
    /// The text is always 10 characters long: `"2500000000"` for -0.025 and ten zeros for
    /// zero.
    pub fn digits(self) -> String {
        format!("{:010}", self.mantissa)
    }

    /// Returns the absolute value.
    pub fn abs(self) -> Real {
        Real {
            negative: false,
            ..self
        }
    }

    /// Returns the integer part, dropping the digits after the decimal point.
    ///
    /// This rounds toward zero, so a negative number moves up. [`Real::fract`] returns
    /// the part that is dropped here.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let x: Real = "-3.7".parse()?;
    /// assert_eq!(x.trunc(), "-3".parse()?);
    /// assert_eq!(x.fract(), "-0.7".parse()?);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn trunc(self) -> Real {
        let e = i32::from(self.exponent);
        if self.is_zero() || e >= 9 {
            return self;
        }
        if e < 0 {
            return Real::ZERO;
        }
        let q = self.mantissa / 10u64.saturating_pow(u32::try_from(9 - e).or_invariant(0));
        let magnitude = Real::from_scaled(q, 0);
        if self.negative { -magnitude } else { magnitude }
    }

    /// Returns the fractional part, with the sign of the number.
    ///
    /// The result is exact, and adding it to [`Real::trunc`] gives the number back. See
    /// there for an example.
    pub fn fract(self) -> Real {
        self.minus(self.trunc()).value
    }

    /// Returns `true` if the number has no fractional part, as zero and every number whose
    /// magnitude is `1E9` or more.
    pub fn is_integer(self) -> bool {
        self.fract().is_zero()
    }

    /// Returns the value as an `i64`, or `None` if it is not an integer of up to 10
    /// digits.
    ///
    /// A number with a fractional part gives `None`, and so does every number whose
    /// magnitude is `1E10` or more, although it is an integer. The result is in
    /// `-9_999_999_999..=9_999_999_999`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// assert_eq!((-Real::from(42_u8)).to_i64(), Some(-42));
    /// assert_eq!(Real::from_scaled(5, -1).to_i64(), None);
    /// assert_eq!(Real::from_scaled(1, 10).to_i64(), None);
    /// ```
    pub fn to_i64(self) -> Option<i64> {
        if !self.is_integer() || self.exponent > 9 {
            return None;
        }
        if self.is_zero() {
            return Some(0);
        }
        let shift = u32::try_from(9 - i32::from(self.exponent)).ok()?;
        let magnitude = i64::try_from(self.mantissa / 10u64.saturating_pow(shift)).ok()?;
        Some(if self.negative { -magnitude } else { magnitude })
    }

    /// Returns the smallest number greater than this one, or `None` if there is none.
    ///
    /// The step is one unit in the 10th significant digit, so it grows with the size of
    /// the number. The neighbors of zero are `-1E-99` and `1E-99`. Only `9.999999999E99`,
    /// the largest number, gives `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let x: Real = "9.999999999".parse()?;
    /// assert_eq!(x.next_up(), Some("10".parse()?));
    /// assert_eq!(Real::ZERO.next_up(), Some("1e-99".parse()?));
    ///
    /// let largest: Real = "9.999999999e99".parse()?;
    /// assert_eq!(largest.next_up(), None);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn next_up(self) -> Option<Real> {
        if self.negative {
            Some(self.next_toward_zero())
        } else {
            self.next_away_from_zero()
        }
    }

    /// Returns the largest number less than this one, or `None` if there is none.
    ///
    /// This is the opposite of [`Real::next_up`], which describes the steps. Only
    /// `-9.999999999E99` gives `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// // Below a power of ten the step is ten times smaller.
    /// assert_eq!(Real::ONE.next_up(), Some("1.000000001".parse()?));
    /// assert_eq!(Real::ONE.next_down(), Some("0.9999999999".parse()?));
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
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

    /// Returns `self + other`, rounded to 10 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let tiny: Real = "1e-10".parse()?;
    /// // 1.0000000001 has 11 digits, so adding `tiny` to 1 changes nothing.
    /// assert_eq!(Real::ONE.plus(tiny).value, Real::ONE);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn plus(self, other: Real) -> Arith {
        if self.is_zero() {
            return Arith::exact(other);
        }
        if other.is_zero() {
            return Arith::exact(self);
        }
        let (big, small) = if self.exponent >= other.exponent {
            (self, other)
        } else {
            (other, self)
        };
        let diff = u32::from(big.exponent.abs_diff(small.exponent));
        if diff > 25 {
            // `small` is far below half a unit in the last place of `big`.
            return Arith::exact(big);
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

    /// Returns `self − other`, rounded to 10 digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// // Subtracting decimal numbers of similar size is exact, unlike 0.3 - 0.1 in binary.
    /// let (x, y): (Real, Real) = ("0.3".parse()?, "0.1".parse()?);
    /// assert_eq!(x.minus(y).value, "0.2".parse()?);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn minus(self, other: Real) -> Arith {
        self.plus(-other)
    }

    /// Returns `self × other`, rounded to 10 digits.
    ///
    /// To add two products without rounding each of them, use [`Real::sum_of_products`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// let x: Real = "1e60".parse()?;
    /// let square = x.times(x);
    /// assert!(square.overflow);
    /// assert_eq!(square.value, "9.999999999e99".parse()?);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn times(self, other: Real) -> Arith {
        if self.is_zero() || other.is_zero() {
            return Arith::exact(Real::ZERO);
        }
        let mag = u128::from(self.mantissa) * u128::from(other.mantissa);
        let exp10 = i32::from(self.exponent) + i32::from(other.exponent) - 18;
        normalize(self.negative != other.negative, mag, exp10)
    }

    /// Returns `a·b + c·d`, computed exactly and rounded once to 10 digits.
    ///
    /// Use this instead of [`Real::times`] and [`Real::plus`] when the two products can
    /// nearly cancel. Rounding them first would lose the digits that remain.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Real;
    ///
    /// // x² is 1.000000002000000001, so x² − y is 1E-18.
    /// let (x, y): (Real, Real) = ("1.000000001".parse()?, "1.000000002".parse()?);
    /// assert_eq!(Real::sum_of_products(x, x, -y, Real::ONE).value, "1e-18".parse()?);
    /// // Rounding x² to 10 digits first gives y, and the difference is lost.
    /// assert_eq!(x.times(x).value.minus(y).value, Real::ZERO);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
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
    pub(crate) fn sum_of_products_f64(a: Real, b: Real, c: Real, d: Real) -> f64 {
        let (negative, magnitude, exp10) = product_sum(a, b, c, d);
        let value: f64 = format!("{magnitude}e{exp10}").parse().or_invariant(0.0);
        if negative { -value } else { value }
    }

    /// Returns `self ÷ other`, rounded to 10 digits.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] if `other` is zero, even if `self` is zero too.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Error, Real};
    ///
    /// let two = Real::from(2_u8);
    /// let three = Real::from(3_u8);
    /// assert_eq!(two.divided_by(three)?.value.to_string(), "6.666666667E-1");
    /// assert_eq!(two.divided_by(Real::ZERO), Err(Error::ImproperMath));
    /// # Ok::<(), Error>(())
    /// ```
    pub fn divided_by(self, other: Real) -> Result<Arith, Error> {
        if other.is_zero() {
            return Err(Error::ImproperMath);
        }
        if self.is_zero() {
            return Ok(Arith::exact(Real::ZERO));
        }
        let mag = u128::from(self.mantissa) * pow10(12) / u128::from(other.mantissa);
        let exp10 = i32::from(self.exponent) - i32::from(other.exponent) - 12;
        Ok(normalize(self.negative != other.negative, mag, exp10))
    }

    /// Returns the square root, rounded to 10 digits.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] if the number is negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Error, Real};
    ///
    /// let two = Real::from(2_u8);
    /// assert_eq!(two.sqrt()?.to_string(), "1.414213562E0");
    /// assert_eq!((-two).sqrt(), Err(Error::ImproperMath));
    /// # Ok::<(), Error>(())
    /// ```
    pub fn sqrt(self) -> Result<Real, Error> {
        if self.negative {
            return Err(Error::ImproperMath);
        }
        if self.is_zero() {
            return Ok(Real::ZERO);
        }
        Ok(Real::sqrt_of_wide(u128::from(self.mantissa), i32::from(self.exponent) - 9).value)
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
    pub(crate) fn round_sig(self, sig: u32) -> Option<(u64, i32)> {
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
    pub(crate) fn round_to_decimals(self, decimals: u32) -> Option<u128> {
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

impl From<u8> for Real {
    fn from(n: u8) -> Real {
        Real::from(u32::from(n))
    }
}

impl From<u16> for Real {
    fn from(n: u16) -> Real {
        Real::from(u32::from(n))
    }
}

/// Converts exactly, since a `u32` has at most 10 digits.
///
/// A larger integer can need rounding, so it has no `From` conversion. Use
/// [`Real::from_scaled`] for it.
impl From<u32> for Real {
    fn from(n: u32) -> Real {
        Real::from_scaled(u64::from(n), 0)
    }
}

impl Neg for Real {
    type Output = Real;

    /// Returns the number with its sign flipped. Zero stays zero.
    fn neg(self) -> Real {
        if self.is_zero() {
            self
        } else {
            Real {
                negative: !self.negative,
                ..self
            }
        }
    }
}

/// The reason a text could not be parsed as a [`Real`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, ThisError)]
pub enum ParseRealError {
    /// The text does not have the form of a number, such as `1 000` or `inf`.
    #[error("not a number")]
    NotANumber,
    /// The number is above `9.999999999E99` in magnitude after rounding to 10 digits.
    #[error("number too large")]
    TooLarge,
}

impl FromStr for Real {
    type Err = ParseRealError;

    /// Parses a decimal number such as `-1.5e3`, rounding it to 10 significant digits.
    ///
    /// The text is an optional `+` or `-`, then digits with at most one `.` and at least
    /// one digit in all, then optionally `e` or `E` with an integer exponent, which can
    /// have a sign. Spaces, digit separators, `inf` and `nan` are not accepted.
    ///
    /// Ties round away from zero. A magnitude below `1E-99` after rounding gives zero.
    /// Text written by the `Display` implementation of [`Real`] reads back as the same
    /// number.
    ///
    /// # Errors
    ///
    /// Returns [`ParseRealError::NotANumber`] if the text does not have this form, and
    /// [`ParseRealError::TooLarge`] if the number is above `9.999999999E99` in magnitude
    /// after rounding.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ParseRealError, Real};
    ///
    /// assert_eq!("-1.5e3".parse(), Ok(-Real::from(1500_u16)));
    /// assert_eq!("1.2345678905".parse::<Real>()?.to_string(), "1.234567891E0");
    /// assert_eq!("1e-120".parse(), Ok(Real::ZERO));
    /// assert_eq!("1e100".parse::<Real>(), Err(ParseRealError::TooLarge));
    /// assert_eq!("1 000".parse::<Real>(), Err(ParseRealError::NotANumber));
    /// # Ok::<(), ParseRealError>(())
    /// ```
    fn from_str(s: &str) -> Result<Real, ParseRealError> {
        let all_digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        let (negative, rest) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s.strip_prefix('+').unwrap_or(s)),
        };
        let (number, exponent) = match rest.split_once(['e', 'E']) {
            Some((number, exponent)) => (number, Some(exponent)),
            None => (rest, None),
        };
        let (int, frac) = number.split_once('.').unwrap_or((number, ""));
        if int.len() + frac.len() == 0 || !all_digits(int) || !all_digits(frac) {
            return Err(ParseRealError::NotANumber);
        }
        // Past this magnitude the exponent cannot change the outcome (it decides only
        // between zero and too large), so it saturates here.
        const EXPONENT_CAP: i64 = 1_000_000_000_000;
        let mut exp = 0_i64;
        if let Some(text) = exponent {
            let (exp_negative, digits) = match text.strip_prefix('-') {
                Some(digits) => (true, digits),
                None => (false, text.strip_prefix('+').unwrap_or(text)),
            };
            if digits.is_empty() || !all_digits(digits) {
                return Err(ParseRealError::NotANumber);
            }
            for b in digits.bytes() {
                exp = (exp * 10 + i64::from(b - b'0')).min(EXPONENT_CAP);
            }
            if exp_negative {
                exp = -exp;
            }
        }
        let digits = || int.bytes().chain(frac.bytes());
        let Some(first) = digits().position(|b| b != b'0') else {
            return Ok(Real::ZERO);
        };
        // Eleven digits settle the rounding: half away from zero looks at the 11th only.
        let (mut mag, mut taken) = (0_u128, 0_u32);
        for b in digits().skip(first).take(11) {
            mag = mag * 10 + u128::from(b - b'0');
            taken += 1;
        }
        mag *= pow10(11 - taken);
        // The exponent of the leading digit, kept far inside `i32` whatever the text.
        let leading = i64::try_from(int.len())
            .unwrap_or(i64::MAX)
            .saturating_sub(i64::try_from(first).unwrap_or(i64::MAX))
            .saturating_sub(1)
            .saturating_add(exp)
            .clamp(-1000, 1000);
        let leading = i32::try_from(leading).or_invariant(0);
        let parsed = normalize(negative, mag, leading - 10);
        if parsed.overflow {
            Err(ParseRealError::TooLarge)
        } else {
            Ok(parsed.value)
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
    /// Writes all 10 digits and the exponent, such as `-1.234567890E5`, or `0` for zero.
    ///
    /// To write a number as the calculator displays it, use
    /// [`Calculator::format`](crate::Calculator::format).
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
    use crate::test_util::r;

    #[test]
    fn neighbors_step_one_unit_in_the_tenth_digit() {
        let one = r(false, 1, 0);
        assert_eq!(one.next_up(), Some(r(false, 1_000_000_001, -9)));
        assert_eq!(one.next_down(), Some(r(false, 9_999_999_999, -10)));
        // Carries across a power of ten, in both signs.
        let nine = r(false, 9_999_999_999, -9);
        assert_eq!(nine.next_up(), Some(r(false, 10, 0)));
        assert_eq!(r(false, 10, 0).next_down(), Some(nine));
        assert_eq!((-nine).next_down(), Some(r(true, 10, 0)));
        assert_eq!(r(true, 10, 0).next_up(), Some(-nine));
        // Around zero.
        let tiny = r(false, 1, -99);
        assert_eq!(Real::ZERO.next_up(), Some(tiny));
        assert_eq!(Real::ZERO.next_down(), Some(-tiny));
        assert_eq!(tiny.next_down(), Some(Real::ZERO));
        assert_eq!((-tiny).next_up(), Some(Real::ZERO));
        // The ends of the range.
        let max = r(false, 9_999_999_999, 90);
        assert_eq!(max.next_up(), None);
        assert_eq!((-max).next_down(), None);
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
        assert!(!(-Real::ZERO).is_negative());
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
        let neg = (-big).times(big);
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

    /// A tie rounds as in the arithmetic and in parsing, whether or not its binary form is
    /// exact: `0.10000000005` is not.
    #[test]
    fn f64_ties_go_away_from_zero() {
        for text in [
            "1000000000.5",
            "-1000000000.5",
            "30517578125",
            "0.10000000005",
            "0.10000000015",
            "1.2345678905e-20",
            "9999999999.5",
        ] {
            let x: f64 = text.parse().unwrap();
            let parsed: Real = text.parse().unwrap();
            assert_eq!(Real::from_f64(x).unwrap().value, parsed, "{text}");
        }
        assert_eq!(
            Real::from_f64_ties_even(1_000_000_000.5).unwrap().value,
            Real::from(1_000_000_000_u32)
        );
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
        assert_eq!(r(true, 42, 0).to_i64(), Some(-42));
        assert_eq!(r(false, 9_999_999_999, 0).to_i64(), Some(9_999_999_999));
        assert_eq!(r(true, 9_999_999_999, 0).to_i64(), Some(-9_999_999_999));
        assert_eq!(r(false, 1, 10).to_i64(), None);
        assert_eq!(x.to_i64(), None);
        assert_eq!(Real::ZERO.to_i64(), Some(0));
        assert_eq!((-Real::ZERO), Real::ZERO);
        assert_eq!(r(true, 0, 5), Real::ZERO);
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
        let diff = sp(a, a, -c, b);
        assert_eq!(diff.value, n(1, -18));
        assert_eq!(Real::sum_of_products_f64(a, a, -c, b), 1e-18);
        // The same product and an exact zero.
        assert_eq!(sp(a, b, -a, b).value, Real::ZERO);
        assert_eq!(sp(Real::ZERO, a, Real::ZERO, b).value, Real::ZERO);
        // One zero product leaves the other, rounded once: 1.5 × 1.5 = 2.25.
        assert_eq!(sp(n(15, -1), n(15, -1), Real::ZERO, a).value, n(225, -2));
        // 1.000000001 × 1.5 = 1.5000000015 is a tie. A term 30 digits down settles it:
        // adding 1E-30 rounds up, subtracting it rounds down.
        let (m, k) = (n(1_000_000_001, -9), n(15, -1));
        let tiny = n(1, -15);
        assert_eq!(sp(m, k, tiny, tiny).value, n(1_500_000_002, -9));
        assert_eq!(sp(m, k, -tiny, tiny).value, n(1_500_000_001, -9));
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
    fn converts_from_small_integers_exactly() {
        assert_eq!(Real::from(7_u8), r(false, 7, 0));
        assert_eq!(Real::from(65_535_u16), r(false, 65_535, 0));
        assert_eq!(Real::from(0_u32), Real::ZERO);
        assert_eq!(Real::from(u32::MAX).to_string(), "4.294967295E9");
    }

    #[test]
    fn negation_flips_the_sign_and_keeps_zero_positive() {
        let x = r(false, 25, -1);
        assert_eq!(-x, r(true, 25, -1));
        assert_eq!(-(-x), x);
        assert_eq!(-Real::ZERO, Real::ZERO);
    }

    fn parsed(text: &str) -> Result<Real, ParseRealError> {
        text.parse()
    }

    #[test]
    fn parses_the_grammar() {
        for (text, expected) in [
            ("0", Real::ZERO),
            ("5", r(false, 5, 0)),
            ("+5", r(false, 5, 0)),
            ("-5", r(true, 5, 0)),
            ("5.", r(false, 5, 0)),
            (".5", r(false, 5, -1)),
            ("-.5", r(true, 5, -1)),
            ("007", r(false, 7, 0)),
            ("1.5e3", r(false, 15, 2)),
            ("1.5E+3", r(false, 15, 2)),
            ("1.5e-3", r(false, 15, -4)),
            ("-0", Real::ZERO),
            ("-0.0e5", Real::ZERO),
            ("1e99", r(false, 1, 99)),
            ("9.999999999e99", r(false, 9_999_999_999, 90)),
            ("1e-99", r(false, 1, -99)),
            ("0.000e-5", Real::ZERO),
        ] {
            assert_eq!(parsed(text), Ok(expected), "{text}");
        }
    }

    #[test]
    fn rejects_text_outside_the_grammar() {
        for text in [
            "", "+", "-", ".", "-.", "e5", ".e5", "1e", "1e+", "1e-", "1e5.5", "1.2.3", "1..2",
            "1e5e5", "--1", "+-1", "1 ", " 1", "1 000", "1,5", "1_000", "inf", "nan", "NaN",
            "Infinity", "0x10", "1f", "١٢", "1e٣", "+e1",
        ] {
            assert_eq!(parsed(text), Err(ParseRealError::NotANumber), "{text:?}");
        }
    }

    #[test]
    fn rounds_half_away_from_zero_without_binary_floats() {
        for (text, expected) in [
            ("1.2345678905", "1.234567891E0"),
            ("-1.2345678905", "-1.234567891E0"),
            ("1.2345678904999999", "1.234567890E0"),
            ("9.9999999995", "1.000000000E1"),
            ("99999999995", "1.000000000E11"),
            ("0.30000000000000004", "3.000000000E-1"),
            ("123456789012345678901234567890", "1.234567890E29"),
            ("5e-100", "0"),
            ("9.9999999995e-100", "1.000000000E-99"),
            ("9.99999999e-100", "0"),
            ("9.99999999949e99", "9.999999999E99"),
        ] {
            assert_eq!(parsed(text).unwrap().to_string(), expected, "{text}");
        }
    }

    #[test]
    fn reports_too_large_instead_of_clamping() {
        for text in [
            "1e100",
            "-1e100",
            "9.9999999995e99",
            "9.9999999999e99",
            "1000e97",
            "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "1e99999999999",
            "1e999999999999999999999999999999",
        ] {
            assert_eq!(parsed(text), Err(ParseRealError::TooLarge), "{text}");
        }
    }

    #[test]
    fn long_texts_and_huge_exponents_neither_panic_nor_misread() {
        assert_eq!(parsed("0e99999999999"), Ok(Real::ZERO));
        assert_eq!(parsed("0e-99999999999"), Ok(Real::ZERO));
        assert_eq!(parsed("1e-99999999999"), Ok(Real::ZERO));
        assert_eq!(parsed("-1e-99999999999999999999999999"), Ok(Real::ZERO));
        let long = "1".repeat(1000);
        assert_eq!(parsed(&long), Err(ParseRealError::TooLarge));
        assert_eq!(
            parsed(&format!("{long}e-990")),
            Ok(r(false, 1_111_111_111, 0))
        );
        assert_eq!(parsed(&format!("0.{}1", "0".repeat(200))), Ok(Real::ZERO));
        assert_eq!(
            parsed(&format!("0.{}1", "0".repeat(98))),
            Ok(r(false, 1, -99))
        );
        assert_eq!(
            parsed(&format!("{}1.5", "0".repeat(200))),
            Ok(r(false, 15, -1))
        );
        assert_eq!(parsed(&"0".repeat(1000)), Ok(Real::ZERO));
        assert_eq!(
            parsed(&format!("1{}", "0".repeat(1000))),
            Err(ParseRealError::TooLarge)
        );
        assert_eq!(
            parsed(&format!("1.{}5e5", "0".repeat(1000))),
            Ok(r(false, 1, 5))
        );
    }

    #[test]
    fn display_reads_back_as_the_same_value() {
        let mut values = vec![
            Real::ZERO,
            Real::ONE,
            r(false, 1, -99),
            r(false, 9_999_999_999, 90),
            r(false, 1_000_000_001, -9),
            r(false, 9_999_999_999, -108),
        ];
        // A fixed pseudo-random sweep of mantissas over every exponent.
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        for exponent in -99..=99 {
            for _ in 0..40 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let mantissa = 1_000_000_000 + (state >> 20) % 9_000_000_000;
                values.push(r(false, mantissa, exponent - 9));
            }
        }
        for x in values {
            for v in [x, -x] {
                assert_eq!(parsed(&v.to_string()), Ok(v), "{v}");
            }
        }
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
