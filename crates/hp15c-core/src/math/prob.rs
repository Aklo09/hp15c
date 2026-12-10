//! Factorial and gamma function, permutations and combinations. The random number
//! generator behind RAN# is internal to the calculator.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};
use std::f64::consts::PI;

/// A positive number with about 27 significant digits, `mant × 10^exp`.
///
/// Products and quotients of integers stay exact while they fit in 27 digits and are
/// rounded to 10 digits once at the end, which avoids the error that rounding after
/// every step would add.
struct Wide {
    mant: u128,
    exp: i32,
}

const WIDE_LIMIT: u128 = 1_000_000_000_000_000_000_000_000_000;

impl Wide {
    fn one() -> Wide {
        Wide { mant: 1, exp: 0 }
    }

    /// Multiplies by a positive `Real`.
    fn mul(&mut self, f: Real) {
        self.mant *= u128::from(f.mantissa());
        self.exp += i32::from(f.exponent()) - 9;
        while self.mant >= WIDE_LIMIT {
            self.mant /= 10;
            self.exp += 1;
        }
    }

    /// Divides by a positive integer.
    fn div(&mut self, d: u64) {
        while self.mant < WIDE_LIMIT {
            self.mant *= 10;
            self.exp -= 1;
        }
        self.mant /= u128::from(d);
    }

    /// Whether the value is certainly above `9.999999999E99`.
    fn overflowed(&self) -> bool {
        let digits = self.mant.checked_ilog10().map_or(0, |l| l + 1);
        i64::from(digits) + i64::from(self.exp) >= 102
    }

    fn into_arith(self) -> Arith {
        if self.overflowed() {
            return Real::from_wide(false, 1, 200);
        }
        Real::from_wide(false, self.mant, self.exp)
    }
}

fn int(n: u64) -> Real {
    Real::from_scaled(false, n, 0)
}

/// Coefficients of the Lanczos approximation with g = 7 and nine terms, accurate to
/// about 15 digits.
const LANCZOS: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// The gamma function for real `z`, in `f64`. Poles (zero and the negative integers)
/// are the caller's concern; arguments above 200 return infinity.
pub fn gamma(z: f64) -> f64 {
    if z > 200.0 {
        return f64::INFINITY;
    }
    if z < 0.5 {
        // Reflection: Γ(z) Γ(1 − z) = π / sin(πz). Reducing z modulo 2 first keeps
        // the sine argument accurate for large |z|.
        let reduced = z - 2.0 * (z / 2.0).floor();
        return PI / ((PI * reduced).sin() * gamma(1.0 - z));
    }
    let z = z - 1.0;
    let t = z + 7.5;
    let series = LANCZOS
        .iter()
        .skip(1)
        .zip(1u8..)
        .fold(LANCZOS[0], |acc, (c, i)| acc + c / (z + f64::from(i)));
    // t^(z + 1/2) is split in two so that it cannot overflow before exp(−t) shrinks it.
    let half = t.powf((z + 0.5) / 2.0);
    (2.0 * PI).sqrt() * half * (-t).exp() * half * series
}

/// Γ(x + 1) for a `Real` argument `x`.
///
/// `x + 1` is never rounded to a `Real`: for x between 9 and 10 it needs 11 digits, and
/// rounding it would cost the last digit of the result. Where `x + 1` is at least 0.5 the
/// sum is taken in `f64`.
///
/// Below that the reflection formula needs `sin(π(x + 1)) = −sin(πx)`. The distance `d`
/// from `x` to the nearest integer `n` is taken exactly in `Real`, and
/// `sin(πx) = (−1)ⁿ sin(πd)` is evaluated from that, so the result stays accurate next to
/// the poles at x = −1, −2, −3, ….
fn gamma_plus_one(x: Real) -> f64 {
    let z = x.to_f64() + 1.0;
    if z >= 0.5 {
        return gamma(z);
    }
    let whole = x.trunc();
    let frac = x.minus(whole).value;
    let nearest = if frac.abs() > Real::from_scaled(false, 5, -1) {
        whole
            .plus(if frac.is_negative() {
                Real::ONE.negated()
            } else {
                Real::ONE
            })
            .value
    } else {
        whole
    };
    let d = x.minus(nearest).value;
    // sin(π(x + 1)) = −(−1)ⁿ sin(πd). `to_integer` gives |n|, which has the parity of n.
    let sign = if nearest.to_integer().is_some_and(|n| n % 2 == 1) {
        1.0
    } else {
        -1.0
    };
    // Γ(x + 1) = π / (sin(π(x + 1)) · Γ(1 − (x + 1))), and 1 − (x + 1) = −x exactly.
    PI / (sign * (PI * d.to_f64()).sin() * gamma(-x.to_f64()))
}

/// `x!` for a non-negative integer, or Γ(x + 1) otherwise.
///
/// Integers up to 69 are computed exactly and rounded once: `69!` is
/// `1.711224524E98`. `70!` and larger overflow.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] if `x` is a negative integer.
pub fn factorial(x: Real) -> Result<Arith, Error> {
    if x.is_integer() {
        if x.is_negative() {
            return Err(Error::ImproperMath);
        }
        let Some(n) = x.to_integer().filter(|&n| n < 70) else {
            return Ok(Real::from_wide(false, 1, 200));
        };
        let mut product = Wide::one();
        for i in 2..=n {
            product.mul(int(i));
        }
        return Ok(product.into_arith());
    }
    Real::from_f64(gamma_plus_one(x))
}

/// Checks that `y` and `x` are non-negative integers below 10^10 with `x ≤ y`.
fn check_counts(y: Real, x: Real) -> Result<(), Error> {
    let valid = y.to_integer().is_some()
        && x.to_integer().is_some()
        && !y.is_negative()
        && !x.is_negative()
        && x <= y;
    if valid {
        Ok(())
    } else {
        Err(Error::ImproperMath)
    }
}

/// Permutations `Py,x = y! / (y − x)!`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] unless `y` and `x` are non-negative integers below
/// 10^10 with `x ≤ y`.
pub fn permutations(y: Real, x: Real) -> Result<Arith, Error> {
    check_counts(y, x)?;
    let count = x.to_integer().or_invariant(0);
    let mut product = Wide::one();
    for i in 0..count {
        // Each factor is at least 1 because i < x ≤ y.
        product.mul(y.minus(int(i)).value);
        if product.overflowed() {
            break;
        }
    }
    Ok(product.into_arith())
}

/// Combinations `Cy,x = y! / (x! (y − x)!)`.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] unless `y` and `x` are non-negative integers below
/// 10^10 with `x ≤ y`.
pub fn combinations(y: Real, x: Real) -> Result<Arith, Error> {
    check_counts(y, x)?;
    // C(y, x) = C(y, y − x); the smaller count needs fewer steps.
    let other = y.minus(x).value;
    let smaller = if other < x { other } else { x };
    let count = smaller.to_integer().or_invariant(0);
    let base = y.minus(smaller).value;
    let mut value = Wide::one();
    for k in 1..=count {
        // After step k the value is C(y − smaller + k, k), which only grows.
        value.mul(base.plus(int(k)).value);
        value.div(k);
        if value.overflowed() {
            break;
        }
    }
    Ok(value.into_arith())
}

/// The random number generator behind RAN#.
///
/// It is a linear congruential generator on a 10-digit seed:
/// `seed' = (1574352261 × seed + 1017980433) mod 10^10`, and the number returned is
/// `seed' / 10^10`. The multiplier and increment reproduce the Owner's Handbook example
/// (pp. 48-49): seed 0.5764 gives 0.3422 then 0.2809. The initial seed is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Rng {
    seed: u64,
}

const RNG_MODULUS: u128 = 10_000_000_000;
const RNG_MULTIPLIER: u128 = 1_574_352_261;
const RNG_INCREMENT: u128 = 1_017_980_433;

impl Rng {
    /// Advances the generator and returns the new number, in [0, 1).
    pub fn next_value(&mut self) -> Real {
        let next = (RNG_MULTIPLIER * u128::from(self.seed) + RNG_INCREMENT) % RNG_MODULUS;
        self.seed = u64::try_from(next).or_invariant(0);
        self.current()
    }

    /// The seed as a number in [0, 1), without advancing the generator.
    pub fn current(&self) -> Real {
        Real::from_scaled(false, self.seed, -10)
    }

    /// Sets the seed to the first ten decimals of `|x|` when `|x| < 1`, so `0.05` gives
    /// the seed 500000000 and `RCL RAN#` returns 0.05. Digits past the tenth decimal are
    /// dropped. Zero gives seed 0.
    ///
    /// For `|x| >= 1` the seed is the 10 mantissa digits as a fraction and the exponent
    /// is ignored, so `12.5` gives the seed 1250000000 and `5E20` gives 5000000000. The
    /// sign is dropped. Measured on an original HP-15C (issue 5).
    pub fn reseed(&mut self, x: Real) {
        let mantissa = x.mantissa();
        let exponent = i32::from(x.exponent());
        // 0.1 <= |x| < 1 has exponent -1 and needs no shift; each lower exponent moves
        // the digits one place right of the tenth decimal's position.
        self.seed = if exponent >= 0 || mantissa == 0 {
            mantissa
        } else {
            let shift = u32::try_from(-exponent - 1).or_invariant(u32::MAX);
            10u64
                .checked_pow(shift)
                .map_or(0, |divisor| mantissa / divisor)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Real {
        int(v)
    }

    #[test]
    fn exact_factorials() {
        assert_eq!(factorial(n(0)).unwrap().value, n(1));
        assert_eq!(factorial(n(5)).unwrap().value, n(120));
        assert_eq!(factorial(n(10)).unwrap().value, n(3_628_800));
        let big = factorial(n(69)).unwrap();
        assert_eq!(big.value.to_string(), "1.711224524E98");
        assert!(!big.overflow);
        assert!(factorial(n(70)).unwrap().overflow);
        assert!(factorial(Real::from_scaled(false, 1, 20)).unwrap().overflow);
        assert_eq!(
            factorial(Real::from_scaled(true, 3, 0)),
            Err(Error::ImproperMath)
        );
    }

    #[test]
    fn gamma_values() {
        let close = |a: f64, b: f64| ((a - b) / b).abs() < 1e-13;
        assert!(close(gamma(0.5), PI.sqrt()));
        assert!(close(gamma(1.5), PI.sqrt() / 2.0));
        assert!(close(gamma(5.0), 24.0));
        assert!(close(gamma(-0.5), -2.0 * PI.sqrt()));
        assert!(close(gamma(-1.5), 4.0 * PI.sqrt() / 3.0));
        assert!(close(gamma(100.5), 9.320_963_104_082_718e156));
        assert!(close(gamma(0.1), 9.513_507_698_668_732));
        assert_eq!(gamma(300.0), f64::INFINITY);
    }

    #[test]
    fn factorial_next_to_a_pole() {
        // x = −2.000000001: the nearest integer is n = −2, at distance d = −10⁻⁹.
        // x! = Γ(x + 1) = π / (sin(π(x + 1)) · Γ(−x)), with
        // sin(π(x + 1)) = −(−1)ⁿ sin(πd) = −sin(−π·10⁻⁹) = π·10⁻⁹
        // and Γ(−x) = Γ(2 + 10⁻⁹) = 1 + 10⁻⁹·ψ(2) = 1 + 0.42278433509·10⁻⁹.
        // So x! = 10⁹ / 1.00000000042278 = 999 999 999.57722, which rounds to
        // 9.999999996E8.
        let x = Real::from_scaled(true, 2_000_000_001, -9);
        assert_eq!(factorial(x).unwrap().value.to_string(), "9.999999996E8");
    }

    #[test]
    fn factorial_next_to_an_odd_pole() {
        // x = −3.000000001, so x + 1 = −2 − 10⁻⁹. Near −2, Γ(−2 + ε) = (1 + ε·ψ(3)) / (2ε),
        // with ε = −10⁻⁹ and ψ(3) = 1.5 − γ = 0.92278433509. So Γ = −5·10⁸ · (1 −
        // 0.92278433509·10⁻⁹) = −499 999 999.53861, which rounds to −4.999999995E8.
        let x = Real::from_scaled(true, 3_000_000_001, -9);
        assert_eq!(factorial(x).unwrap().value.to_string(), "-4.999999995E8");
    }

    #[test]
    fn factorial_keeps_last_digit_when_x_plus_one_needs_eleven_digits() {
        // x + 1 = 10.999999999 has 11 digits. Γ(11 − 10⁻⁹) = 10! · (1 − 10⁻⁹·ψ(11)), with
        // ψ(11) = H₁₀ − γ = 2.9289682540 − 0.5772156649 = 2.3517525891. So
        // 3 628 800 · (1 − 2.3517525891·10⁻⁹) = 3 628 799.9914660.
        let x = Real::from_scaled(false, 9_999_999_999, -9);
        assert_eq!(factorial(x).unwrap().value.to_string(), "3.628799991E6");
        // x = 9.876543219: Γ(10.876543219), from a 50-digit Stirling series, is
        // 2 716 353.37044.
        let x = Real::from_scaled(false, 9_876_543_219, -9);
        assert_eq!(factorial(x).unwrap().value.to_string(), "2.716353370E6");
    }

    #[test]
    fn non_integer_factorial() {
        let half = factorial(Real::from_scaled(false, 5, -1)).unwrap().value;
        assert_eq!(half.to_string(), "8.862269255E-1");
        assert!(factorial(Real::from_scaled(false, 695, -1)).is_ok());
    }

    #[test]
    fn counting() {
        assert_eq!(permutations(n(5), n(3)).unwrap().value, n(60));
        assert_eq!(combinations(n(5), n(3)).unwrap().value, n(10));
        assert_eq!(permutations(n(5), n(0)).unwrap().value, n(1));
        assert_eq!(combinations(n(52), n(5)).unwrap().value, n(2_598_960));
        assert_eq!(
            combinations(n(69), n(34)).unwrap().value.to_string(),
            "5.609313891E19"
        );
        assert_eq!(
            permutations(n(69), n(69)).unwrap().value.to_string(),
            "1.711224524E98"
        );
        assert!(permutations(n(70), n(70)).unwrap().overflow);
        assert!(combinations(n(1000), n(500)).unwrap().overflow);
        assert_eq!(permutations(n(3), n(5)), Err(Error::ImproperMath));
        assert_eq!(
            combinations(Real::from_scaled(false, 25, -1), n(1)),
            Err(Error::ImproperMath)
        );
        // Arguments of 10^10 or more are not allowed.
        let huge = Real::from_scaled(false, 1, 10);
        assert_eq!(permutations(huge, n(2)), Err(Error::ImproperMath));
        assert_eq!(combinations(huge, n(2)), Err(Error::ImproperMath));
        assert_eq!(permutations(huge, huge), Err(Error::ImproperMath));
        assert_eq!(combinations(n(5), huge), Err(Error::ImproperMath));
        assert!(permutations(n(9_999_999_999), n(2)).is_ok());
        assert_eq!(
            permutations(n(5), Real::from_scaled(true, 1, 0)),
            Err(Error::ImproperMath)
        );
    }

    #[test]
    fn generator_sequence() {
        let mut rng = Rng::default();
        // (1574352261 × 0 + 1017980433) mod 10^10.
        assert_eq!(rng.next_value().to_string(), "1.017980433E-1");
        // (1574352261 × 1017980433 + 1017980433) mod 10^10.
        assert_eq!(rng.next_value().to_string(), "7.365289446E-1");
        rng.reseed(Real::from_scaled(true, 1_234_567_890, -9));
        assert_eq!(rng.current().to_string(), "1.234567890E-1");
    }

    #[test]
    fn reseed_takes_the_first_ten_decimals() {
        let mut rng = Rng::default();
        // Measured on an original HP-15C (issue 5): .05 STO RAN# RCL RAN# gives 0.05.
        rng.reseed(Real::from_scaled(false, 5, -2));
        assert_eq!(rng.current(), Real::from_scaled(false, 5, -2));
        rng.reseed(Real::from_scaled(false, 5, -1));
        assert_eq!(rng.current(), Real::from_scaled(false, 5, -1));
        // A negative number seeds with its magnitude.
        rng.reseed(Real::from_scaled(true, 5, -2));
        assert_eq!(rng.current(), Real::from_scaled(false, 5, -2));
        // 0.0123456789 keeps all ten decimals; digits past the tenth are dropped.
        rng.reseed(Real::from_scaled(false, 1_234_567_891, -11));
        assert_eq!(rng.current(), Real::from_scaled(false, 123_456_789, -10));
        rng.reseed(Real::from_scaled(false, 9_999_999_999, -20));
        assert_eq!(rng.current(), Real::ZERO);
        rng.reseed(Real::ZERO);
        assert_eq!(rng.current(), Real::ZERO);
        // Measured on an original HP-15C (issue 5): 1 or more keeps the mantissa digits.
        rng.reseed(Real::from_scaled(false, 1_234_567_890, -9));
        assert_eq!(rng.current().to_string(), "1.234567890E-1");
    }
}
