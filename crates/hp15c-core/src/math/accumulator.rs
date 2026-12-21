//! A test-only exact sum of products of [`Real`]s.
//!
//! It checks [`Real::sum_of_products`] and the `plus`, `times`, `divided_by` and `sqrt` of
//! [`Real`]: each is computed twice, by the library and by the [`Accumulator`], and the two
//! must agree.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real, pow10};

/// Decimal limbs of the accumulator: base 10^18.
const BASE: u64 = 1_000_000_000_000_000_000;
const BASE_DIGITS: usize = 18;
/// Limbs held: 540 digits, a little more than the span of a product of two `Real`s.
const LIMBS: usize = 30;
/// The exponent of the last digit of limb 0.
///
/// A product of two `Real`s has its last digit at `10^-216` at the lowest.
const LOW_EXP: i32 = -216;
/// Digits kept of the sum when it is rounded, divided or square-rooted.
const KEPT_DIGITS: usize = 27;

type Limbs = [u64; LIMBS];

/// Adds `v` to the limbs starting at limb `at`.
///
/// Anything past the last limb is dropped.
fn add_at(limbs: &mut Limbs, at: usize, v: u128) {
    let base = u128::from(BASE);
    let mut carry = v;
    let mut i = at;
    while carry > 0 {
        let Some(limb) = limbs.get_mut(i) else { return };
        let sum = u128::from(*limb) + carry % base;
        carry = carry / base + sum / base;
        *limb = u64::try_from(sum % base).or_invariant(0);
        i += 1;
    }
}

/// Compares two magnitudes.
fn compare(a: &Limbs, b: &Limbs) -> std::cmp::Ordering {
    a.iter().rev().cmp(b.iter().rev())
}

/// Returns `a − b` for `a ≥ b`.
fn subtract(a: &Limbs, b: &Limbs) -> Limbs {
    let mut out = [0; LIMBS];
    let mut borrow = 0;
    for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
        let (d, under) = match x.checked_sub(y + borrow) {
            Some(d) => (d, 0),
            None => (x + BASE - y - borrow, 1),
        };
        *o = d;
        borrow = under;
    }
    out
}

/// An exact sum of products of [`Real`]s.
///
/// Terms are added as exact integers on a fixed decimal grid, so there is no rounding and
/// no loss to cancellation until the sum is turned into a [`Real`] by
/// [`round`](Accumulator::round), or divided or square-rooted by
/// [`divided_by`](Accumulator::divided_by) and [`sqrt`](Accumulator::sqrt). The grid
/// covers every product of two `Real`s, about `1E-198` to `1E199`, and many of them.
#[derive(Clone, Debug)]
pub struct Accumulator {
    positive: Limbs,
    negative: Limbs,
}

impl Default for Accumulator {
    fn default() -> Self {
        Accumulator::new()
    }
}

impl Accumulator {
    /// Creates a sum of zero.
    pub fn new() -> Accumulator {
        Accumulator {
            positive: [0; LIMBS],
            negative: [0; LIMBS],
        }
    }

    /// Adds `magnitude × 10^exp10` with the given sign.
    fn add_term(&mut self, negative: bool, magnitude: u128, exp10: i32) {
        if magnitude == 0 {
            return;
        }
        let Ok(offset) = usize::try_from(exp10 - LOW_EXP) else {
            return;
        };
        let shifted =
            magnitude.saturating_mul(pow10(u32::try_from(offset % BASE_DIGITS).or_invariant(0)));
        let limbs = if negative {
            &mut self.negative
        } else {
            &mut self.positive
        };
        add_at(limbs, offset / BASE_DIGITS, shifted);
    }

    /// Adds `x` to the sum.
    pub fn add_real(&mut self, x: Real) {
        self.add_term(
            x.is_negative(),
            u128::from(x.mantissa()),
            i32::from(x.exponent()) - 9,
        );
    }

    /// Subtracts `x` from the sum.
    pub fn sub_real(&mut self, x: Real) {
        self.add_real(-x);
    }

    /// Adds the exact product `a·b` to the sum.
    pub fn add_product(&mut self, a: Real, b: Real) {
        if a.is_zero() || b.is_zero() {
            return;
        }
        self.add_term(
            a.is_negative() != b.is_negative(),
            u128::from(a.mantissa()) * u128::from(b.mantissa()),
            i32::from(a.exponent()) + i32::from(b.exponent()) - 18,
        );
    }

    /// Subtracts the exact product `a·b` from the sum.
    pub fn sub_product(&mut self, a: Real, b: Real) {
        self.add_product(-a, b);
    }

    /// Returns the sum as sign, a 27-digit integer in `10^26..10^27` and the exponent of
    /// its last digit, or `None` for zero.
    ///
    /// Digits beyond the 27th are cut off, which cannot change the rounding to 10 digits
    /// because that looks only at the 11th.
    fn leading(&self) -> Option<(bool, u128, i32)> {
        let (negative, magnitude) = match compare(&self.positive, &self.negative) {
            std::cmp::Ordering::Equal => return None,
            std::cmp::Ordering::Greater => (false, subtract(&self.positive, &self.negative)),
            std::cmp::Ordering::Less => (true, subtract(&self.negative, &self.positive)),
        };
        let top = magnitude.iter().rposition(|&l| l != 0)?;
        let mut digits = String::new();
        for (i, limb) in magnitude.iter().take(top + 1).rev().enumerate() {
            if i == 0 {
                digits += &limb.to_string();
            } else {
                digits += &format!("{limb:0width$}", width = BASE_DIGITS);
            }
        }
        let total = digits.len();
        let kept = total.min(KEPT_DIGITS);
        let mut n: u128 = digits.get(..kept)?.parse().ok()?;
        n *= pow10(u32::try_from(KEPT_DIGITS - kept).ok()?);
        let exp10 = LOW_EXP + i32::try_from(total).ok()? - i32::try_from(KEPT_DIGITS).ok()?;
        Some((negative, n, exp10))
    }

    /// Returns the sum rounded once to 10 digits, half away from zero.
    ///
    /// A sum above `9.999999999E99` in magnitude clamps and sets `overflow`. A sum below
    /// `1E-99` is 0.
    pub fn round(&self) -> Arith {
        match self.leading() {
            Some((negative, n, exp10)) => Real::from_wide(negative, n, exp10),
            None => Arith::exact(Real::ZERO),
        }
    }

    /// Returns the sum divided by `divisor`, rounded once to 10 digits.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] (Error 0) if `divisor` is zero.
    pub fn divided_by(&self, divisor: Real) -> Result<Arith, Error> {
        if divisor.is_zero() {
            return Err(Error::ImproperMath);
        }
        let Some((negative, n, exp10)) = self.leading() else {
            return Ok(Arith::exact(Real::ZERO));
        };
        // The quotient has at least 16 digits, so its 11th digit is right.
        let quotient = n / u128::from(divisor.mantissa());
        let exp10 = exp10 - (i32::from(divisor.exponent()) - 9);
        Ok(Real::from_wide(
            negative != divisor.is_negative(),
            quotient,
            exp10,
        ))
    }

    /// Returns the square root of the sum, rounded once to 10 digits.
    ///
    /// A negative sum gives 0.
    pub fn sqrt(&self) -> Arith {
        let Some((false, mut n, mut exp10)) = self.leading() else {
            return Arith::exact(Real::ZERO);
        };
        if exp10.rem_euclid(2) == 1 {
            n *= 10;
            exp10 -= 1;
        }
        // 36 digits at most: far below the 2^128 of a `u128`.
        n *= pow10(8);
        exp10 -= 8;
        Real::from_wide(false, n.isqrt(), exp10 / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Xorshift;

    fn e(mantissa: u64, exp10: i32) -> Real {
        Real::from_scaled(mantissa, exp10)
    }

    #[test]
    fn accumulator_is_exact_under_cancellation() {
        // (1E20 + 3)·(1E10 + 7) has more than 20 digits; subtracting the part a 10-digit
        // rounding would keep leaves the exact remainder.
        let big = e(1_000_000_000, 11);
        let a = e(1_000_000_003, 0);
        let mut sum = Accumulator::new();
        sum.add_product(big, e(1, 0));
        sum.add_product(e(1, 0), e(1, 0));
        sum.sub_product(big, e(1, 0));
        assert_eq!(sum.round().value, e(1, 0));
        // 1.000000001 × 1.000000001 = 1.000000002000000001; minus 1.000000002 leaves 1E-18.
        let x = e(1_000_000_001, -9);
        let mut sum = Accumulator::new();
        sum.add_product(x, x);
        sum.sub_real(e(1_000_000_002, -9));
        assert_eq!(sum.round().value, e(1, -18));
        // Terms at the two ends of the range of a product.
        let mut sum = Accumulator::new();
        let (huge, tiny) = (e(9_999_999_999, 90), e(1, -99));
        sum.add_product(huge, huge);
        sum.add_product(tiny, tiny);
        sum.sub_product(huge, huge);
        assert_eq!(sum.round().value, Real::ZERO);
        let mut sum = Accumulator::new();
        sum.add_product(huge, e(1, 0));
        sum.add_product(a, tiny);
        assert_eq!(sum.round().value, huge);
    }

    #[test]
    fn a_sum_of_reals_keeps_all_21_digits_of_1e20_plus_1() {
        // The sum 1E20 + 1 needs 21 digits, and none of them is lost.
        let mut sum = Accumulator::new();
        sum.add_real(e(1, 20));
        sum.add_real(Real::ONE);
        sum.sub_real(e(1, 20));
        assert_eq!(sum.round().value, Real::ONE);
    }

    #[test]
    fn accumulator_rounds_half_away_from_zero_and_clamps() {
        let mut sum = Accumulator::new();
        sum.add_real(e(1, 0));
        sum.add_real(e(5, -10)); // 1.0000000005
        assert_eq!(sum.round().value, e(1_000_000_001, -9));
        let mut sum = Accumulator::new();
        sum.sub_real(e(1, 0));
        sum.sub_real(e(5, -10));
        assert_eq!(sum.round().value, -e(1_000_000_001, -9));
        let mut sum = Accumulator::new();
        sum.add_product(e(5, 60), e(5, 60));
        let out = sum.round();
        assert!(out.overflow);
        assert_eq!(out.value, e(9_999_999_999, 90));
        let mut sum = Accumulator::new();
        sum.add_product(e(1, -60), e(1, -60));
        assert_eq!(sum.round(), Arith::exact(Real::ZERO));
        assert_eq!(Accumulator::new().round(), Arith::exact(Real::ZERO));
    }

    #[test]
    fn a_sum_of_two_squares_of_1e60_overflows_and_clamps() {
        // 1E60·1E60 + 1E60·1E60 is above the range.
        let big = e(1, 60);
        let mut sum = Accumulator::new();
        sum.add_product(big, big);
        sum.add_product(big, big);
        let rounded = sum.round();
        assert!(rounded.overflow);
        assert_eq!(rounded.value, e(9_999_999_999, 90));
    }

    #[test]
    fn division_and_square_root_of_a_sum() {
        let mut sum = Accumulator::new();
        sum.add_real(e(1, 0));
        assert_eq!(
            sum.divided_by(e(3, 0)).unwrap().value,
            e(3_333_333_333, -10)
        );
        assert_eq!(
            sum.divided_by(-e(3, 0)).unwrap().value,
            -e(3_333_333_333, -10)
        );
        assert_eq!(sum.divided_by(Real::ZERO), Err(Error::ImproperMath));
        let mut sum = Accumulator::new();
        sum.add_real(e(2, 0));
        assert_eq!(sum.sqrt().value, e(1_414_213_562, -9));
        let mut sum = Accumulator::new();
        sum.add_real(e(2, 1)); // 20: odd exponent of the last digit is handled
        assert_eq!(sum.sqrt().value, e(4_472_135_955, -9));
    }

    #[test]
    fn a_cancelled_sum_divides_exactly_and_not_by_zero() {
        // (1E20 + 1 − 1E20) / 3
        let mut sum = Accumulator::new();
        sum.add_real(e(1, 20));
        sum.add_real(Real::ONE);
        sum.sub_real(e(1, 20));
        let third = sum.divided_by(Real::from(3_u8)).unwrap();
        assert_eq!(third.value.to_string(), "3.333333333E-1");
        assert_eq!(sum.divided_by(Real::ZERO), Err(Error::ImproperMath));
    }

    #[test]
    fn the_root_of_a_sum_of_squares_out_of_range_is_in_range() {
        // The length of (1E60, 1E60) needs squares that are out of the range of a `Real`.
        let big = e(1, 60);
        let mut sum = Accumulator::new();
        sum.add_product(big, big);
        sum.add_product(big, big);
        let length = sum.sqrt();
        assert!(!length.overflow);
        assert_eq!(length.value.to_string(), "1.414213562E60");
    }

    /// The smallest and largest 10-digit mantissas.
    const MANTISSA_MIN: u64 = 1_000_000_000;
    const MANTISSA_MAX: u64 = 9_999_999_999;

    /// A mantissa that is at, or within 20 of, 0, 1000000000, 5000000000 (a rounding tie) or
    /// 9999999999, or else any 10-digit one.
    fn mantissa(rng: &mut Xorshift) -> u64 {
        let near = |base: u64, rng: &mut Xorshift| {
            let delta = rng.next() % 41;
            (base + delta).saturating_sub(20).min(MANTISSA_MAX)
        };
        match rng.below(8) {
            0 => rng.next() % 21 * u64::from(rng.below(3) != 0),
            1 => near(MANTISSA_MIN, rng),
            2 => near(5_000_000_000, rng),
            3 => near(MANTISSA_MAX, rng),
            4 => MANTISSA_MIN + rng.next() % (MANTISSA_MAX - MANTISSA_MIN + 1),
            5 => 5_000_000_000,
            6 => MANTISSA_MIN,
            _ => MANTISSA_MAX,
        }
    }

    /// A decade exponent at or near ±99, small, or anywhere in range.
    fn exponent(rng: &mut Xorshift) -> i32 {
        let delta = i32::try_from(rng.next() % 5).unwrap();
        match rng.below(5) {
            0 => 99 - delta,
            1 => -99 + delta,
            2 => i32::try_from(rng.next() % 9).unwrap() - 4,
            _ => i32::try_from(rng.next() % 199).unwrap() - 99,
        }
    }

    /// A `Real` drawn to hit the edges of range and rounding.
    fn operand(rng: &mut Xorshift) -> Real {
        let negative = rng.below(2) == 0;
        let magnitude = Real::from_scaled(mantissa(rng), exponent(rng) - 9);
        if negative { -magnitude } else { magnitude }
    }

    /// `Real::sum_of_products` and the `Accumulator` are two independent exact-sum
    /// implementations (128-bit with a rounding hint, and 540-digit limbs). They must agree
    /// on the rounded value and the overflow flag for `a·b + c·d`, and the `Accumulator` must
    /// agree with the plain `plus`, `times`, `divided_by` and `sqrt` of `Real`, so that each
    /// implementation checks the other. Operands are drawn at the edges of mantissa and
    /// exponent range, where rounding ties and clamping occur.
    #[test]
    fn exact_sums_agree() {
        let mut rng = Xorshift(0x1234_5678_9ABC_DEF1);
        let mut overflows = 0;
        for _ in 0..20_000 {
            let (a, b, c, d) = (
                operand(&mut rng),
                operand(&mut rng),
                operand(&mut rng),
                operand(&mut rng),
            );
            let what = format!("{a:?} {b:?} {c:?} {d:?}");

            let mut sum = Accumulator::new();
            sum.add_product(a, b);
            sum.add_product(c, d);
            let expected = sum.round();
            overflows += usize::from(expected.overflow);
            assert_eq!(
                Real::sum_of_products(a, b, c, d),
                expected,
                "a*b+c*d: {what}"
            );

            let mut sum = Accumulator::new();
            sum.add_real(a);
            sum.add_real(b);
            assert_eq!(a.plus(b), sum.round(), "plus: {what}");

            let mut sum = Accumulator::new();
            sum.add_product(a, b);
            assert_eq!(a.times(b), sum.round(), "times: {what}");

            let mut sum = Accumulator::new();
            sum.add_real(a);
            assert_eq!(a.divided_by(b), sum.divided_by(b), "divided_by: {what}");

            let root = a.abs();
            let mut sum = Accumulator::new();
            sum.add_product(root, Real::ONE);
            assert_eq!(
                root.sqrt().map(Arith::exact),
                Ok(sum.sqrt()),
                "sqrt: {what}"
            );
        }
        assert!(overflows > 100, "only {overflows} overflows were drawn");
    }
}
