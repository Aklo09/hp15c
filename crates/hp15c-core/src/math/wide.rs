//! The firmware's 13-digit internal number, shared by the matrix arithmetic
//! ([`linalg`](super::linalg)), ∫ ([`integrate`](super::integrate)), SOLVE
//! ([`solve`](super::solve)) and the radius of →P ([`conv`](super::conv)).
//!
//! A [`Wide`] is `mantissa × 10^exp10`. The calculator computes with 13 digits, cut
//! toward zero, and stores 10 digits, rounded half away from zero (called "half up" for
//! ∫). The methods here are those steps, found by running the HP-15C ROM in a simulator:
//!
//! - [`Wide::mul13`]: the exact product, truncated to 13 digits.
//! - [`Wide::add13`] and [`Wide::sub13`]: the exact sum or difference, truncated to 13
//!   digits, except that the smaller operand is dropped when its leading digit is 14 or
//!   more places below the larger one's.
//! - [`Wide::div13`]: the exact quotient, truncated to 13 digits.
//! - [`Wide::to_real`]: a stored [`Real`], rounded half away from zero, with the overflow
//!   clamp and the underflow to 0.
//! - [`Wide::divide10`] and [`Wide::sqrt10`]: an exact quotient or root, rounded the same
//!   way.
//!
//! ∫ also needs the exact sum and product ([`Wide::plus_exact`], [`Wide::times_exact`]), a
//! cut to any number of digits ([`Wide::cut`], with the shorthands [`Wide::trunc13`] and
//! [`Wide::round10`]) and the exact quotient of a value by a ratio of integers
//! ([`Wide::scaled`]).
//!
//! With the `serde` feature a `Wide` is saved as text such as `-123E-5` for −0.00123.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real, digit_count, pow10};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// The most digits a mantissa holds after an exact sum or product, so that it fits in an
/// `i128` (which has 38).
const WORK_DIGITS: u32 = 37;

/// The digits of a stored value read back from text.
#[cfg(feature = "serde")]
const STORED_DIGITS: u32 = 14;

/// The largest decimal exponent of a value read back from text, far beyond the
/// calculator's ±99.
const STORED_EXPONENT: i32 = 1000;

/// How a cut to fewer digits rounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rounding {
    /// Toward zero.
    Down,
    /// To the nearest, a tie away from zero.
    HalfUp,
}

/// Returns the number of decimal digits of `m`, counting 0 as one digit.
fn digits_of(m: u128) -> u32 {
    digit_count(m).max(1)
}

/// Cuts the magnitude `m` to `p` digits and returns the new magnitude and the number of
/// digits dropped.
fn cut_magnitude(m: u128, p: u32, mode: Rounding) -> (u128, u32) {
    let d = digits_of(m);
    if d <= p {
        return (m, 0);
    }
    let dropped = d - p;
    let unit = pow10(dropped);
    let (q, rem) = (m / unit, m % unit);
    let up = mode == Rounding::HalfUp && rem >= unit / 2;
    (q + u128::from(up), dropped)
}

/// A 13-digit internal number of the firmware: `mantissa × 10^exp10`.
///
/// The mantissa has at most 13 digits once it has been through [`Wide::mul13`] or
/// [`Wide::add13`]; a stored [`Real`] has 10. The decimal exponent is not range-checked.
/// Two values are equal when they are the same number, whatever their mantissa's trailing
/// zeros, and they are ordered by value.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wide {
    mantissa: i128,
    exp10: i32,
}

impl PartialEq for Wide {
    fn eq(&self, other: &Wide) -> bool {
        let (a, b) = (self.normalized(), other.normalized());
        a.mantissa == b.mantissa && a.exp10 == b.exp10
    }
}

impl Eq for Wide {}

impl Ord for Wide {
    fn cmp(&self, other: &Wide) -> Ordering {
        let (a, b) = (self.normalized(), other.normalized());
        let (sign_a, sign_b) = (a.mantissa.signum(), b.mantissa.signum());
        if sign_a != sign_b {
            return sign_a.cmp(&sign_b);
        }
        // Same sign, so compare the magnitudes: first the leading digit, then the digits
        // with the shorter mantissa padded with zeros. Only the shorter one is padded, to
        // the other's digit count. Against a 39-digit mantissa the padded value can exceed
        // `u128::MAX` and saturate; it then exceeds every `i128` magnitude, so the order is
        // still right.
        let digits = a.digits().max(b.digits());
        let magnitude = a.leading_exp().cmp(&b.leading_exp()).then_with(|| {
            let pad = |w: Wide| {
                w.mantissa
                    .unsigned_abs()
                    .saturating_mul(pow10(digits - w.digits()))
            };
            pad(a).cmp(&pad(b))
        });
        if sign_a < 0 {
            magnitude.reverse()
        } else {
            magnitude
        }
    }
}

impl PartialOrd for Wide {
    fn partial_cmp(&self, other: &Wide) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Wide {
    pub const ZERO: Wide = Wide {
        mantissa: 0,
        exp10: 0,
    };
    pub const ONE: Wide = Wide {
        mantissa: 1,
        exp10: 0,
    };

    /// Creates the number `mantissa × 10^exp10`, for constants.
    pub const fn literal(mantissa: i128, exp10: i32) -> Wide {
        Wide { mantissa, exp10 }
    }

    /// Creates the value `±magnitude × 10^exp10`.
    pub fn from_parts(negative: bool, magnitude: u128, exp10: i32) -> Wide {
        let m = i128::try_from(magnitude).unwrap_or(i128::MAX);
        Wide {
            mantissa: if negative { -m } else { m },
            exp10,
        }
    }

    pub fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    pub fn is_negative(self) -> bool {
        self.mantissa < 0
    }

    pub fn negated(self) -> Wide {
        Wide {
            mantissa: -self.mantissa,
            exp10: self.exp10,
        }
    }

    /// Returns the value without its sign.
    pub fn abs(self) -> Wide {
        Wide {
            mantissa: self.mantissa.abs(),
            exp10: self.exp10,
        }
    }

    /// Returns the number of decimal digits of the mantissa (1 for zero).
    fn digits(self) -> u32 {
        digits_of(self.mantissa.unsigned_abs())
    }

    /// Returns the decimal exponent of the leading digit.
    pub fn leading_exp(self) -> i32 {
        self.exp10 + i32::try_from(self.digits()).or_invariant(1) - 1
    }

    /// Returns the same value without trailing zeros in the mantissa; zero has exponent
    /// 0.
    fn normalized(self) -> Wide {
        let (mut m, mut e) = (self.mantissa, self.exp10);
        if m == 0 {
            return Wide::ZERO;
        }
        while m % 10 == 0 {
            m /= 10;
            e = e.saturating_add(1);
        }
        Wide {
            mantissa: m,
            exp10: e,
        }
    }

    /// Returns the value cut to `digits` digits in the given way, as a `Wide`.
    ///
    /// A value with `digits` digits or fewer is unchanged. The exponent is not limited.
    /// [`Wide::trunc13`] and [`Wide::round10`] are the cuts the firmware makes.
    pub fn cut(self, digits: u32, mode: Rounding) -> Wide {
        let (magnitude, dropped) = cut_magnitude(self.mantissa.unsigned_abs(), digits, mode);
        Wide::from_parts(
            self.mantissa < 0,
            magnitude,
            self.exp10
                .saturating_add(i32::try_from(dropped).or_invariant(0)),
        )
        .normalized()
    }

    /// Returns the value cut toward zero to 13 digits, as a `Wide`.
    pub fn trunc13(self) -> Wide {
        self.cut(13, Rounding::Down)
    }

    /// Returns the value rounded half away from zero to 10 digits, as a `Wide`.
    ///
    /// Unlike [`Wide::to_real`], which converts to a stored [`Real`], the exponent is not
    /// limited: nothing is clamped at `9.999999999E99` and nothing below `1E-99` becomes 0.
    pub fn round10(self) -> Wide {
        self.cut(10, Rounding::HalfUp)
    }

    /// Returns the same value with a 13-digit mantissa, for a nonzero number of at most
    /// 13 digits.
    fn widened(self) -> Wide {
        let pad = 13u32.saturating_sub(self.digits());
        Wide {
            mantissa: self.mantissa * 10i128.saturating_pow(pad),
            exp10: self.exp10 - i32::try_from(pad).or_invariant(0),
        }
    }

    /// Returns one unit in the 10th significant digit, or 0 for 0.
    pub fn unit_in_last_place(self) -> Wide {
        if self.is_zero() {
            return Wide::ZERO;
        }
        Wide::from_parts(false, 1, self.leading_exp() - 9)
    }

    /// Returns the mantissa at the exponent `exp10`, with the digits below it cut toward
    /// zero.
    fn aligned(self, exp10: i32) -> i128 {
        if self.exp10 >= exp10 {
            let shift = u32::try_from(self.exp10 - exp10).unwrap_or(u32::MAX);
            self.mantissa.saturating_mul(10i128.saturating_pow(shift))
        } else {
            let shift = u32::try_from(exp10 - self.exp10).unwrap_or(u32::MAX);
            let divisor = i128::try_from(pow10(shift)).unwrap_or(i128::MAX);
            self.mantissa / divisor
        }
    }

    /// Returns the sum, exactly, unless it needs more than 37 digits: the digits of the
    /// smaller term below that are cut toward zero.
    pub fn plus_exact(self, other: Wide) -> Wide {
        if self.is_zero() {
            return other;
        }
        if other.is_zero() {
            return self;
        }
        let top = self.leading_exp().max(other.leading_exp());
        let work = i32::try_from(WORK_DIGITS).or_invariant(37);
        let exp10 = self.exp10.min(other.exp10).max(top - (work - 1));
        Wide {
            mantissa: self.aligned(exp10) + other.aligned(exp10),
            exp10,
        }
    }

    /// Returns the difference, exactly (see [`Wide::plus_exact`]).
    pub fn minus_exact(self, other: Wide) -> Wide {
        self.plus_exact(other.negated())
    }

    /// Returns the product, exactly unless it needs more than 37 digits: the last digits
    /// of the longer factor are cut toward zero first.
    pub fn times_exact(self, other: Wide) -> Wide {
        if self.is_zero() || other.is_zero() {
            return Wide::ZERO;
        }
        // Normalized first, so that which digits a long product cuts does not depend on
        // trailing zeros (a reloaded value has none).
        let (x, y) = (self.normalized(), other.normalized());
        let (mut a, mut b) = (x.mantissa.unsigned_abs(), y.mantissa.unsigned_abs());
        let (mut exp_a, mut exp_b) = (x.exp10, y.exp10);
        let (da, db) = (digits_of(a), digits_of(b));
        if da + db > WORK_DIGITS {
            let extra = da + db - WORK_DIGITS;
            let shift = i32::try_from(extra).or_invariant(0);
            if da >= db {
                a /= pow10(extra);
                exp_a = exp_a.saturating_add(shift);
            } else {
                b /= pow10(extra);
                exp_b = exp_b.saturating_add(shift);
            }
        }
        Wide::from_parts(
            self.is_negative() != other.is_negative(),
            a.saturating_mul(b),
            exp_a.saturating_add(exp_b),
        )
        .normalized()
    }

    /// Returns `self × n / d` cut to `p` digits from the exact quotient, with `mode`
    /// `Down` or `HalfUp`.
    ///
    /// The divisor `d` must not be zero (a zero gives 0) and `self × n` must stay below
    /// 3.4×10³⁸, the range of a `u128` (a stored value times a power of 4 does, and so
    /// does a 28-digit value times a 10-digit one).
    pub fn scaled(self, n: u128, d: u128, p: u32, mode: Rounding) -> Wide {
        if self.is_zero() || n == 0 || d == 0 {
            return Wide::ZERO;
        }
        let num = self.mantissa.unsigned_abs().saturating_mul(n);
        // Enough digits that the quotient has more than `p`, so the cut sees its tail.
        let s = (p + digits_of(d) + 1).saturating_sub(digits_of(num));
        let quotient = num.saturating_mul(pow10(s)) / d;
        let (magnitude, dropped) = cut_magnitude(quotient, p, mode);
        let exp10 = i64::from(self.exp10) - i64::from(s) + i64::from(dropped);
        Wide::from_parts(
            self.is_negative(),
            magnitude,
            i32::try_from(exp10).unwrap_or(if exp10 < 0 { i32::MIN } else { i32::MAX }),
        )
    }

    /// Returns the nearest stored number, half away from zero.
    ///
    /// Unlike [`Wide::round10`], which stays a `Wide`, this converts to a [`Real`]: an
    /// overflow clamps and is reported, and a value below `1E-99` is 0.
    pub fn to_real(self) -> Arith {
        if self.is_zero() {
            return Arith::exact(Real::ZERO);
        }
        Real::from_wide(self.mantissa < 0, self.mantissa.unsigned_abs(), self.exp10)
    }

    /// Returns `true` if the value could be a stored one: at most 14 digits and a
    /// moderate exponent.
    #[cfg(feature = "serde")]
    pub fn is_storable(self) -> bool {
        let n = self.normalized();
        n.digits() <= STORED_DIGITS && n.exp10.unsigned_abs() <= STORED_EXPONENT.unsigned_abs()
    }
}

impl From<Real> for Wide {
    fn from(x: Real) -> Wide {
        Wide::from_parts(
            x.is_negative(),
            u128::from(x.mantissa()),
            i32::from(x.exponent()) - 9,
        )
    }
}

/// The text `-123E-5` for −0.00123: the mantissa digits without trailing zeros, `E`, the
/// exponent.
impl fmt::Display for Wide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.normalized();
        write!(f, "{}E{}", n.mantissa, n.exp10)
    }
}

impl FromStr for Wide {
    type Err = String;

    /// Reads the text of [`Display`](fmt::Display): an optional `-`, at most 14 digits, `E`
    /// and an exponent from −1000 to 1000.
    fn from_str(text: &str) -> Result<Wide, String> {
        let bad = || format!("{text:?} is not a decimal like -123E-5");
        let (mantissa, exp) = text.split_once('E').ok_or_else(bad)?;
        let (negative, digits_text) = match mantissa.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, mantissa),
        };
        if digits_text.is_empty() || !digits_text.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        let magnitude: u128 = digits_text.parse().map_err(|_| bad())?;
        let exp: i32 = exp.parse().map_err(|_| bad())?;
        if digits_of(magnitude) > 14 || !(-STORED_EXPONENT..=STORED_EXPONENT).contains(&exp) {
            return Err(format!("{text:?} is too large for a stored value"));
        }
        Ok(Wide::from_parts(negative, magnitude, exp).normalized())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Wide {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Wide {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Wide, D::Error> {
        use serde::de::Error as _;
        let text = String::deserialize(deserializer)?;
        let value: Wide = text.parse().map_err(D::Error::custom)?;
        if value.is_storable() {
            Ok(value)
        } else {
            Err(D::Error::custom(format!("{text:?} is out of range")))
        }
    }
}

/// The firmware's 13-digit arithmetic and its stored-result steps.
impl Wide {
    /// Returns the product truncated toward zero to 13 digits.
    ///
    /// The product is the exact one while the operands have at most 37 significant digits
    /// together, which always holds for 13-digit values. Longer operands do not overflow,
    /// but the longer factor is cut first, as in [`Wide::times_exact`], so the result may
    /// differ from the truncated exact product.
    pub fn mul13(self, other: Wide) -> Wide {
        self.times_exact(other).trunc13()
    }

    /// Returns the sum of two 13-digit numbers: if the smaller one's leading digit is 14 or
    /// more places below the larger one's, the larger one alone; otherwise the exact sum
    /// truncated toward zero to 13 digits.
    ///
    /// The smaller operand is not cut or rounded first.
    pub fn add13(self, other: Wide) -> Wide {
        if self.is_zero() {
            return other.trunc13();
        }
        if other.is_zero() {
            return self.trunc13();
        }
        let (big, small) = if self.leading_exp() >= other.leading_exp() {
            (self, other)
        } else {
            (other, self)
        };
        if small.leading_exp() < big.leading_exp() - 13 {
            return big.trunc13();
        }
        big.plus_exact(small).trunc13()
    }

    /// Returns the difference of two 13-digit numbers, as [`Wide::add13`] of the negation
    /// of `other`.
    pub fn sub13(self, other: Wide) -> Wide {
        self.add13(other.negated())
    }

    /// Returns the exact quotient `self / d`, truncated toward zero to 13 digits, or `None`
    /// if `d` is zero.
    ///
    /// The operands are cut to 17 digits first, which changes nothing for the 13-digit
    /// results of [`Wide::mul13`] and [`Wide::add13`] or a stored [`Real`].
    pub fn div13(self, d: Wide) -> Option<Wide> {
        if d.is_zero() {
            return None;
        }
        if self.is_zero() {
            return Some(Wide::ZERO);
        }
        let (n, d) = (self.cut(17, Rounding::Down), d.cut(17, Rounding::Down));
        let (a, b) = (n.mantissa.unsigned_abs(), d.mantissa.unsigned_abs());
        // Enough digits that the integer quotient has at least 14, so its cut to 13 sees the
        // exact quotient's digits. The product stays below 10^31.
        let shift = (14 + digits_of(b)).saturating_sub(digits_of(a));
        let quotient = a * pow10(shift) / b;
        let exp10 = i64::from(n.exp10) - i64::from(d.exp10) - i64::from(shift);
        Some(
            Wide::from_parts(
                n.is_negative() != d.is_negative(),
                quotient,
                i32::try_from(exp10).unwrap_or(if exp10 < 0 { i32::MIN } else { i32::MAX }),
            )
            .trunc13(),
        )
    }

    /// Returns `self / d` rounded to 10 digits from the exact quotient.
    ///
    /// The numerator `self` must have at most 13 digits, as the result of
    /// [`Wide::mul13`], [`Wide::add13`] or a stored [`Real`] has; more digits can overflow
    /// the quotient.
    ///
    /// # Errors
    ///
    /// [`Error::ImproperMath`] if `d` is zero.
    pub fn divide10(self, d: Real) -> Result<Arith, Error> {
        if d.is_zero() {
            return Err(Error::ImproperMath);
        }
        if self.is_zero() {
            return Ok(Arith::exact(Real::ZERO));
        }
        // A 13-digit numerator over a 10-digit divisor, with 14 more digits, leaves a
        // quotient of at least 16 digits, so its 11th digit is right.
        let n = self.widened();
        let quotient = n.mantissa.unsigned_abs() * pow10(14) / u128::from(d.mantissa());
        Ok(Real::from_wide(
            (n.mantissa < 0) != d.is_negative(),
            quotient,
            n.exp10 - 14 - (i32::from(d.exponent()) - 9),
        ))
    }

    /// Returns the square root of a non-negative number, rounded to 10 digits from the
    /// exact root.
    ///
    /// A negative number gives 0. The value must have at most 13 digits, as a result of
    /// [`Wide::add13`] has; a value of about 18 digits or more would overflow.
    pub fn sqrt10(self) -> Arith {
        if self.mantissa <= 0 {
            return Arith::exact(Real::ZERO);
        }
        let w = self.widened();
        // `widened` leaves exactly 13 digits, well within what `sqrt_of_wide` accepts.
        Real::sqrt_of_wide(w.mantissa.unsigned_abs(), w.exp10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Wide {
        let (mantissa, exp) = text.split_once('E').unwrap_or((text, "0"));
        let (negative, digits_text) = mantissa
            .strip_prefix('-')
            .map_or((false, mantissa), |rest| (true, rest));
        let (whole, fraction) = digits_text.split_once('.').unwrap_or((digits_text, ""));
        let magnitude: u128 = format!("{whole}{fraction}").parse().unwrap();
        let places = i32::try_from(fraction.len()).unwrap();
        Wide::from_parts(negative, magnitude, exp.parse::<i32>().unwrap() - places)
    }

    #[test]
    fn equal_values_are_equal_whatever_the_zeros() {
        assert_eq!(d("1.500"), d("1.5"));
        assert_eq!(Wide::from_parts(true, 0, 5), Wide::ZERO);
        assert_eq!(d("1200").to_string(), "12E2");
        assert_eq!(d("1200").leading_exp(), 3);
        assert_eq!(d("0.0123").leading_exp(), -2);
    }

    #[test]
    fn truncating_and_rounding() {
        assert_eq!(d("1.2345678901234").trunc13(), d("1.234567890123"));
        assert_eq!(d("-1.99").cut(2, Rounding::Down), d("-1.9"));
        // Half up is half away from zero.
        assert_eq!(d("1.2345678905").round10(), d("1.234567891"));
        assert_eq!(d("-1.2345678905").round10(), d("-1.234567891"));
        assert_eq!(d("1.2345678904999").round10(), d("1.234567890"));
        assert_eq!(d("9.9999999996").round10(), d("10"));
    }

    #[test]
    fn exact_sums_and_products() {
        assert_eq!(
            d("1").minus_exact(d("0.000000000000001")),
            d("0.999999999999999")
        );
        assert_eq!(d("2").minus_exact(d("2")), Wide::ZERO);
        assert_eq!(d("123456789.1").times_exact(d("-0.1")), d("-12345678.91"));
        // A term 40 digits below is cut off before the sum.
        assert_eq!(d("1").minus_exact(d("1E-40")), d("1"));
    }

    #[test]
    fn the_firmware_add_drops_a_term_14_places_below() {
        // 13 places below: the exact sum is cut to 13 digits.
        assert_eq!(d("1").add13(d("-1E-13")), d("0.9999999999999"));
        // 14 places below: the larger one alone, so not 0.9999999999999.
        assert_eq!(d("1").add13(d("-1E-14")), d("1"));
        assert_eq!(d("1.234567890123").add13(d("1E-20")), d("1.234567890123"));
        assert_eq!(d("0.1").add13(d("0.2")), d("0.3"));
    }

    #[test]
    fn the_firmware_difference_is_the_sum_of_the_negation() {
        assert_eq!(d("1").sub13(d("1E-13")), d("0.9999999999999"));
        assert_eq!(d("1").sub13(d("1E-14")), d("1"));
        assert_eq!(d("0.3").sub13(d("0.5")), d("-0.2"));
        assert_eq!(Wide::ZERO.sub13(d("2")), d("-2"));
    }

    #[test]
    fn the_firmware_product_is_truncated_and_cannot_overflow() {
        assert_eq!(d("1.5").mul13(d("-2")), d("-3"));
        assert_eq!(
            d("1.234567890123").mul13(d("1.234567890123")),
            d("1.524157875322")
        );
        // Operands of 28 digits have a 56-digit product, beyond an `i128`: no overflow, and
        // the longer factor is cut first (the exact square is 1.524157875323...).
        let long = d("1.234567890123456789012345678");
        assert_eq!(long.mul13(long), d("1.524157875171"));
    }

    #[test]
    fn the_firmware_quotient_is_truncated_to_13_digits() {
        let q = |n: &str, m: &str| d(n).div13(d(m)).unwrap();
        assert_eq!(q("1", "3"), d("0.3333333333333"));
        assert_eq!(q("2", "3"), d("0.6666666666666"));
        assert_eq!(q("-2", "3"), d("-0.6666666666666"));
        assert_eq!(q("2", "-3"), d("-0.6666666666666"));
        assert_eq!(q("-1", "-7"), d("0.1428571428571"));
        assert_eq!(q("1", "8"), d("0.125"));
        // A long dividend over a short divisor, and the reverse.
        assert_eq!(q("1.234567890123", "1E-5"), d("123456.7890123"));
        assert_eq!(q("5", "1.234567890123"), d("4.050000036451"));
        assert_eq!(q("1E-40", "3E60"), d("0.3333333333333E-100"));
        assert_eq!(q("0", "7"), Wide::ZERO);
        assert!(d("1").div13(Wide::ZERO).is_none());
    }

    #[test]
    fn division_by_a_scale_cuts_the_exact_quotient() {
        assert_eq!(
            d("2").scaled(1, 3, 13, Rounding::Down),
            d("0.6666666666666")
        );
        assert_eq!(d("2").scaled(1, 3, 10, Rounding::HalfUp), d("0.6666666667"));
        // An exact tie rounds up.
        assert_eq!(d("1").scaled(1, 2, 1, Rounding::HalfUp), d("0.5"));
        assert_eq!(
            d("1.234567890125").scaled(1, 1, 10, Rounding::HalfUp),
            d("1.234567890")
        );
        assert_eq!(
            d("1.2345678905").scaled(1, 1, 10, Rounding::HalfUp),
            d("1.234567891")
        );
        assert_eq!(
            d("-1").scaled(4, 3, 13, Rounding::Down),
            d("-1.333333333333")
        );
    }

    #[test]
    fn comparison_and_text() {
        assert!(d("1.5") <= d("1.5"));
        assert!(d("-2") <= d("0"));
        assert!(d("0.0001") > d("0"));
        assert!(d("-2") < d("-1.5"));
        assert!(d("-1.5") > d("-2"));
        assert!(d("1E-40") > Wide::ZERO);
        assert!(d("-1E-40") < Wide::ZERO);
        assert!(d("12") < d("100"));
        assert!(d("1.2345678901234567") > d("1.234567890123456"));
        assert!(d("-1.2345678901234567") < d("-1.234567890123456"));
        assert_eq!(d("1.50").cmp(&d("1.5")), Ordering::Equal);
        assert!(d("1") < d("1.0000000000000000000000000000001"));
        assert_eq!("-123E-5".parse::<Wide>().unwrap(), d("-0.00123"));
        assert_eq!(d("-0.00123").to_string(), "-123E-5");
        for bad in [
            "12",
            "E5",
            "+1E5",
            "123456789012345E0",
            "1E1001",
            "1E-1001",
            "1E-2147483648",
            "0E-2147483648",
            "1E2147483647",
        ] {
            assert!(bad.parse::<Wide>().is_err(), "{bad}");
        }
    }
}
