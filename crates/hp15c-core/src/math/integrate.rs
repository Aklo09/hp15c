//! The numerical integration behind ∫ (`f × label`), as a state machine that does not
//! know about the calculator.
//!
//! An [`Integrator`] is given the limits and the display digit count. It names the x at
//! which the function must be evaluated ([`Integrator::status`]), takes the function
//! value ([`Integrator::feed`]) and returns the next x or the final [`Integral`]. The
//! caller owns the function, so the same machine runs a user's program on the calculator
//! and a Rust closure in a test.
//!
//! The method is the one of Owner's Handbook Appendix E (pp. 240-248), Advanced Functions
//! Handbook p. 41 and Kahan's article (HP Journal, August 1980, p. 26), carried out with the
//! firmware's own arithmetic, so that the sample points, the sample count, the integral and
//! the uncertainty agree with the calculator's digit for digit. The arithmetic was found
//! with the HP-15C ROM in a simulator (2026-12-14) and checked against the sixteen runs
//! measured on an original HP-15C (`docs/measurements.md`). See "∫" in `docs/decisions.md`
//! for what it leaves open.
//!
//! Inside the routine a value has 13 digits and is cut toward zero (written T below). A
//! value stored in a 10-digit register is rounded half up (R10). A T(x + y) is the firmware's
//! add: the exact sum cut to 13 digits, except that a term whose leading digit is 14 or more
//! places below the other one's is dropped. A sum or product with no T is exact. The width
//! of the interval, ℓ = T(b − a), is itself cut. The arithmetic is in `math/wide.rs`,
//! shared with the matrix functions and SOLVE.
//!
//! 1. **Nodes.** Iteration k samples 2^(k−1) new nodes. Iteration 1 is the midpoint
//!    R10(T(a + b)/2). Iteration k ≥ 2 has the pairs i = 0 to 2^(k−2) − 1 at
//!    u = ∓(2i + 1)/2^(k−1) of the substitution x = m + h(3u − u³)/2, with the low node
//!    sampled first. With t = 1 − |u| and s = R10(T(R10(t²)·(3 − t)/4)), the low node is
//!    L = T(a + R10(ℓ·s)) rounded to R10(L), and the high node R10(T(T(a + b) − L)),
//!    mirrored from the unrounded L. The weight is w = T(1.5(1 − u²)). The ends are never
//!    sampled.
//! 2. **Sums,** reset in each iteration. S = T(S + T(w·(f_low + f_high))) per pair, with
//!    1.5·f for the midpoint. The uncertainty sum is a 10-digit register,
//!    D = R10(D + T(w·(δ_low + δ_high))), with R10(1.5·δ) for the midpoint. δ is half a unit
//!    in the last digit that the display shows of f: 0.5·10^(m − n) in SCI n and ENG n for
//!    f with the exponent m (m = −99 for f = 0), 0.5·10^−min(n, 10 − integer digits) in FIX n,
//!    and 0.5·10^(m − 9) in FIX from 1E10 (Owner's Handbook pp. 245-248).
//! 3. **Average.** Tₖ is the weighted average of all samples so far, as the recursion
//!    Tₖ = T(A/(1 − 4⁻ᵏ)) with A = T(P/2 + M), P = T(Tₖ₋₁ − T(Tₖ₋₁/4^(k−1))) and
//!    M = S/2ᵏ, where P/2 and M are cut to 14 digits and the quotient is exact before its
//!    cut. T₀ is 0. The calculator stores T10 = R10(Tₖ) and keeps ε = Tₖ − T10.
//! 4. **Uncertainty.** ΔTₖ = R10(R10(T(Pu + Mu)/2)/(1 − 4⁻ᵏ)) with Mu = R10(D/2^(k−1)) and
//!    Pu = ΔTₖ₋₁(1 − 4^(1−k)) cut to 10 digits.
//! 5. **Romberg table,** as the 10-digit offsets d₁ to d₃ of the columns from T10, where
//!    column i exists for i ≤ min(k − 1, 3). With c = R10(Tₖ − Tₖ₋₁) and
//!    δT = T10ₖ − T10ₖ₋₁: d₁ = R10(ε + T(c/3)) and, from iteration 3 and 4,
//!    dᵢ = R10(dᵢ₋₁ + T(T(T(δT + dᵢ₋₁) − dᵢ₋₁′)/(4ⁱ − 1))) with dᵢ₋₁′ of the iteration
//!    before.
//! 6. **Stopping,** from iteration 3. For i = 1 to min(k − 2, 3) in order, column i has
//!    converged when |δT + dᵢ − dᵢ′|·|ℓ| ≤ 3·(ΔTₖ·|ℓ| + ½ ulp), where ulp is one unit in the
//!    10th digit of (T10 + dᵢ)·ℓ. The first converged column ends the integration
//!    with the column min(i + 1, 3). The ½ is fitted: ¼ to ¾ all fit the measurements.
//!    After [`MAX_ITERATIONS`] iterations it ends with the last column anyway.
//! 7. **Result.** X = R10(T(T(T10 + d)·ℓ)) and Y = R10(T(T(ΔT·|ℓ|) + h)), where d is the
//!    offset of the column that ended the integration and h is half a unit in the 10th
//!    digit of X (0 for X = 0). A Y below 1E−99 is 0, and X and Y are limited to
//!    ±9.999999999E99.
//!
//! # What is not known
//!
//! About 1.5% of random integrals still differ from the calculator in the last digits:
//! nodes within 13 digits of a rounding tie (no rule found), a stop one iteration early or
//! late when the test of step 6 is within a few percent of its limit, and the offsets of
//! columns 2 and 3 for large function values. The calculator's limit on iterations is above
//! 16 (runs reached 131 071 and 262 143 samples) and was not found, so [`MAX_ITERATIONS`] is
//! *unverified*. The model does not cover equal limits.
//!
//! With the `serde` feature, a `Wide` is saved as text, `-123E-5` for
//! −0.00123, so that a state saved in the middle of an integration continues exactly.

use super::wide::{Rounding, Wide};
use crate::number::Real;

/// The most iterations: 2¹⁶ − 1 = 65 535 samples.
///
/// Beyond it the integration ends with whatever it has. *Unverified*: the calculator's
/// limit is above 16 and was not found.
pub const MAX_ITERATIONS: u8 = 16;

/// The smallest digit count that is told apart: `FIX I` and the like with a more negative
/// I count as this (Owner's Handbook p. 247).
pub const MIN_DIGITS: i8 = -6;

/// The largest digit count, from `FIX 9`, `SCI 9` and `ENG 9`.
pub const MAX_DIGITS: i8 = 9;

/// The first iteration that can end the integration.
///
/// The calculator never stops after fewer than 7 samples (measured).
const FIRST_TESTED: u8 = 3;

/// The last Romberg column that is used.
const MAX_COLUMN: usize = 3;

/// A column has converged when its change is at most this multiple of the uncertainty,
/// counting half a unit in the 10th digit of the answer in it.
const TOLERANCE: Wide = Wide::literal(3, 0);

/// The weight of the first sample, 1.5.
const ONE_AND_A_HALF: Wide = Wide::literal(15, -1);

/// The factor of the half ulp in the convergence test of step 6, ½.
const HALF: Wide = Wide::literal(5, -1);

/// The divisors 4ⁱ − 1 in the formulas of the offsets d₂ and d₃ of step 5 (i = 2 and 3).
const COLUMN_DIVISORS: [u128; MAX_COLUMN - 1] = [15, 63];

/// How the display format sets the uncertainty of each sample, with the digit count n
/// from [`MIN_DIGITS`] to [`MAX_DIGITS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Digits {
    /// FIX n: an absolute uncertainty of 0.5·10⁻ⁿ below 1E10, or more for a long integer
    /// part.
    ///
    /// For a sample below 1E10 in magnitude it is 0.5·10^−min(n, 10 − d), where d is the
    /// number of digits of its integer part (1 for 0 and for a magnitude below 10). It
    /// grows once the integer part takes more than 10 − n digits: for FIX 9 it is 5E−10 for
    /// 0.5, 5E−6 for 12345 and 5E−2 for 123456789. From 1E10 up in magnitude it is
    /// 0.5·10^(m − 9) for a sample with exponent m.
    Fixed(i8),
    /// SCI n or ENG n: a relative uncertainty, 0.5·10^(m − n) for a sample with exponent m.
    Scientific(i8),
}

impl Digits {
    /// Returns the digit count, from [`MIN_DIGITS`] to [`MAX_DIGITS`].
    pub fn count(self) -> i8 {
        match self {
            Digits::Fixed(n) | Digits::Scientific(n) => n,
        }
    }

    /// Returns the same format with the count limited to [`MIN_DIGITS`] to
    /// [`MAX_DIGITS`].
    fn clamped(self) -> Digits {
        let n = self.count().clamp(MIN_DIGITS, MAX_DIGITS);
        match self {
            Digits::Fixed(_) => Digits::Fixed(n),
            Digits::Scientific(_) => Digits::Scientific(n),
        }
    }

    /// Returns the uncertainty δ of a sample with the value `f`: half a unit in the last
    /// digit the display shows of it.
    fn uncertainty_of(self, f: Real) -> Wide {
        let n = i32::from(self.count());
        let m = i32::from(f.exponent());
        let exponent = match self {
            Digits::Fixed(_) if !f.is_zero() && m >= 10 => m - 9,
            Digits::Fixed(_) => {
                let integer_digits = if f.is_zero() { 1 } else { (m + 1).max(1) };
                -n.min(10 - integer_digits)
            }
            Digits::Scientific(_) if f.is_zero() => -99 - n,
            Digits::Scientific(_) => m - n,
        };
        Wide::from_parts(false, 5, exponent - 1)
    }
}

/// What a finished integration found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Integral {
    /// The integral.
    pub value: Real,
    /// Its uncertainty: how far from the true integral the value can be from the rounding
    /// of the function values alone, plus half a unit in the 10th digit of the value.
    /// Never negative.
    pub uncertainty: Real,
    /// `true` if the value or the uncertainty was too large and was clamped to
    /// ±9.999999999E99.
    pub overflow: bool,
}

/// What to do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Evaluate the function at this x and feed the result.
    Evaluate(Real),
    /// The integration is over.
    Done(Integral),
}

/// What iteration k − 1 left for iteration k: its average, its uncertainty and its offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Previous {
    /// Tₖ₋₁, 13 digits (0 before the first iteration).
    average: Wide,
    /// ΔTₖ₋₁, 10 digits.
    uncertainty: Wide,
    /// The offsets d₁ to d₃ of the columns from R10(Tₖ₋₁); those past column
    /// min(k − 2, 3) are 0.
    offsets: [Wide; MAX_COLUMN],
}

/// The integration: feed it function values, and it says where to sample next.
///
/// With the `serde` feature, a `Wide` is saved as text such as `-123E-5` for
/// −0.00123. Deserializing fails on a state that cannot occur:
///
/// - a number that is not such text, has more than 14 digits or an exponent beyond ±1000;
/// - an iteration or node outside the range;
/// - a sample count that disagrees with the iteration and node;
/// - a function value held for the low node of a pair when the next node is not a high one,
///   or missing when it is;
/// - an offset past the columns the previous iteration filled;
/// - a digit count outside [`MIN_DIGITS`] to [`MAX_DIGITS`];
/// - equal limits without a finished result.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "IntegratorRepr"))]
pub struct Integrator {
    a: Real,
    b: Real,
    digits: Digits,
    /// The iteration being sampled, from 1 to [`MAX_ITERATIONS`].
    iteration: u8,
    /// Which of the iteration's new nodes is next, from 0 to 2^(iteration − 1) − 1.
    node: u32,
    /// f at the low node of the pair under way, once the high node is next.
    low: Option<Real>,
    /// S of this iteration so far, 13 digits.
    sum: Wide,
    /// D of this iteration so far, 10 digits.
    sum_uncertainty: Wide,
    previous: Previous,
    /// The latest completed approximation: the answer the finished iteration would give
    /// from its highest column, whether or not it had converged.
    approximation: Real,
    /// The samples taken.
    samples: u32,
    finished: Option<Integral>,
}

/// The shape of [`Integrator`] before its state is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct IntegratorRepr {
    a: Real,
    b: Real,
    digits: Digits,
    iteration: u8,
    node: u32,
    low: Option<Real>,
    sum: Wide,
    sum_uncertainty: Wide,
    previous: Previous,
    approximation: Real,
    samples: u32,
    finished: Option<Integral>,
}

#[cfg(feature = "serde")]
impl TryFrom<IntegratorRepr> for Integrator {
    type Error = String;

    fn try_from(v: IntegratorRepr) -> Result<Self, String> {
        if !(1..=MAX_ITERATIONS).contains(&v.iteration) {
            return Err(format!(
                "iteration {}, not 1 to {MAX_ITERATIONS}",
                v.iteration
            ));
        }
        if v.node >= nodes_in(v.iteration) {
            return Err(format!(
                "node {} of iteration {}, which has {}",
                v.node,
                v.iteration,
                nodes_in(v.iteration)
            ));
        }
        if !(MIN_DIGITS..=MAX_DIGITS).contains(&v.digits.count()) {
            return Err(format!(
                "digit count {}, not {MIN_DIGITS} to {MAX_DIGITS}",
                v.digits.count()
            ));
        }
        let high_next = v.iteration >= 2 && v.node % 2 == 1;
        if v.low.is_some() != high_next {
            return Err(format!(
                "node {} of iteration {} {} a held function value",
                v.node,
                v.iteration,
                if high_next { "needs" } else { "has no use for" }
            ));
        }
        let filled = usize::from(v.iteration).saturating_sub(2).min(MAX_COLUMN);
        if v.previous.offsets.iter().skip(filled).any(|d| !d.is_zero()) {
            return Err(format!(
                "an offset past column {filled} in iteration {}",
                v.iteration
            ));
        }
        let expected_samples = nodes_through(v.iteration - 1).saturating_add(v.node);
        if v.samples != expected_samples {
            return Err(format!(
                "{} samples taken but the iteration and node say {expected_samples}",
                v.samples
            ));
        }
        if v.finished.is_none() && v.a == v.b {
            return Err("equal limits have no integration to run".to_string());
        }
        Ok(Integrator {
            a: v.a,
            b: v.b,
            digits: v.digits,
            iteration: v.iteration,
            node: v.node,
            low: v.low,
            sum: v.sum,
            sum_uncertainty: v.sum_uncertainty,
            previous: v.previous,
            approximation: v.approximation,
            samples: v.samples,
            finished: v.finished,
        })
    }
}

/// Returns the number of new nodes of iteration `k`: 2^(k−1).
fn nodes_in(k: u8) -> u32 {
    1u32 << (k - 1)
}

/// Returns the number of nodes of iterations 1 to `k`: 2ᵏ − 1.
#[cfg(feature = "serde")]
fn nodes_through(k: u8) -> u32 {
    (1u32 << k) - 1
}

/// Returns 4ᵏ.
fn four_to(k: u32) -> u128 {
    4u128.saturating_pow(k)
}

/// Returns half of `w`, rounded half away from zero to 10 digits from the exact quotient.
fn halved10(w: Wide) -> Wide {
    w.scaled(1, 2, 10, Rounding::HalfUp)
}

/// What the answer of a finished iteration is, before it is stored.
struct Answer {
    value: Wide,
    uncertainty: Wide,
    overflow: bool,
}

impl Integrator {
    /// Starts the integral of the function from `a` to `b`, with the uncertainty of each
    /// sample set by `digits` (the count is limited to [`MIN_DIGITS`] to
    /// [`MAX_DIGITS`]).
    ///
    /// With `a` equal to `b` there is nothing to sample: [`Integrator::status`] is done
    /// at once, with the value 0 and the uncertainty 0. *Unverified.* With `b` below `a`
    /// the integral is the negative of the one from `b` to `a`.
    pub fn new(a: Real, b: Real, digits: Digits) -> Integrator {
        let finished = (a == b).then_some(Integral {
            value: Real::ZERO,
            uncertainty: Real::ZERO,
            overflow: false,
        });
        Integrator {
            a,
            b,
            digits: digits.clamped(),
            iteration: 1,
            node: 0,
            low: None,
            sum: Wide::ZERO,
            sum_uncertainty: Wide::ZERO,
            // Iteration 0 has no nodes: its average is 0.
            previous: Previous {
                average: Wide::ZERO,
                uncertainty: Wide::ZERO,
                offsets: [Wide::ZERO; MAX_COLUMN],
            },
            approximation: Real::ZERO,
            samples: 0,
            finished,
        }
    }

    /// Returns what to do now: the x to evaluate next, or the result if the integration
    /// is over.
    pub fn status(&self) -> Step {
        match self.finished {
            Some(integral) => Step::Done(integral),
            None => Step::Evaluate(self.node_x()),
        }
    }

    /// Returns the limits a and b the integration was started with.
    pub fn limits(&self) -> (Real, Real) {
        (self.a, self.b)
    }

    /// Returns how many function values the integrator has taken.
    #[cfg(test)]
    pub fn samples(&self) -> u32 {
        self.samples
    }

    /// Returns the latest completed approximation, or 0 before the first iteration is
    /// done; the final value once the integration is over.
    pub fn approximation(&self) -> Real {
        match self.finished {
            Some(integral) => integral.value,
            None => self.approximation,
        }
    }

    /// Takes f at the x that [`Integrator::status`] named and returns the next x or the
    /// result.
    ///
    /// After [`Step::Done`], further calls return the same result and take nothing.
    pub fn feed(&mut self, f: Real) -> Step {
        if self.finished.is_some() {
            return self.status();
        }
        self.samples += 1;
        if self.iteration == 1 {
            let delta = self.digits.uncertainty_of(f);
            self.sum = ONE_AND_A_HALF.times_exact(Wide::from(f)).trunc13();
            self.sum_uncertainty = ONE_AND_A_HALF.times_exact(delta).round10();
        } else if self.node.is_multiple_of(2) {
            // The low node: the pair is summed when the high node is in.
            self.low = Some(f);
            self.node += 1;
            return self.status();
        } else {
            let low = self.low.take().unwrap_or(f);
            self.add_pair(low, f);
        }
        self.node += 1;
        if self.node >= nodes_in(self.iteration) {
            self.finish_iteration();
        }
        self.status()
    }

    /// Adds the pair of the current node with the function values `low` and `high` to S
    /// and D.
    fn add_pair(&mut self, low: Real, high: Real) {
        let (_, weight) = self.pair(self.node / 2);
        let values = Wide::from(low).plus_exact(Wide::from(high));
        let terms = weight.times_exact(values).trunc13();
        self.sum = self.sum.add13(terms);
        let deltas = self
            .digits
            .uncertainty_of(low)
            .plus_exact(self.digits.uncertainty_of(high));
        let spread = weight.times_exact(deltas).trunc13();
        self.sum_uncertainty = self.sum_uncertainty.plus_exact(spread).round10();
    }

    /// Returns the unrounded low node L and the weight of pair `i` of the current
    /// iteration (k ≥ 2).
    fn pair(&self, i: u32) -> (Wide, Wide) {
        let m = u32::from(self.iteration) - 1;
        let two_m = 1u128 << m;
        let j = u128::from(2 * i + 1);
        // t = 1 − j/2ᵐ = n/2ᵐ.
        let n = two_m.saturating_sub(j);
        let t_squared = Wide::ONE.scaled(n * n, four_to(m), 10, Rounding::HalfUp);
        // (3 − t)/4 = (3·2ᵐ − n)/2^(m+2), written out in decimals.
        let cubic = Wide::from_parts(
            false,
            (3 * two_m - n) * 5u128.pow(m + 2),
            -i32::try_from(m + 2).unwrap_or(0),
        );
        let s = t_squared.times_exact(cubic).trunc13().round10();
        let low = Wide::from(self.a).add13(self.width().times_exact(s).round10());
        let weight = Wide::ONE.scaled(3 * (four_to(m) - j * j), 2 * four_to(m), 13, Rounding::Down);
        (low, weight)
    }

    /// Returns the width b − a of the interval in 13 digits.
    fn width(&self) -> Wide {
        Wide::from(self.b).sub13(Wide::from(self.a))
    }

    /// Returns the x of the next node, as a 10-digit number.
    fn node_x(&self) -> Real {
        let (a, b) = (Wide::from(self.a), Wide::from(self.b));
        if self.iteration == 1 {
            return halved10(a.add13(b)).to_real().value;
        }
        let (low, _) = self.pair(self.node / 2);
        let x = if self.node.is_multiple_of(2) {
            low
        } else {
            a.add13(b).sub13(low)
        };
        x.to_real().value
    }

    /// Completes iteration k: the new average, uncertainty and offsets, and the test for
    /// the end.
    fn finish_iteration(&mut self) {
        let k = u32::from(self.iteration);
        let previous = self.previous;
        let four_k = four_to(k);
        let denominator = four_k - 1;
        // The average (3) and its uncertainty (4).
        let m = self.sum.scaled(1, 1 << k, 14, Rounding::Down);
        let p = previous.average.sub13(previous.average.scaled(
            1,
            four_to(k - 1),
            13,
            Rounding::Down,
        ));
        let half_p = p.scaled(1, 2, 14, Rounding::Down);
        let average = half_p
            .add13(m)
            .scaled(four_k, denominator, 13, Rounding::Down);
        let t10 = average.round10();
        let epsilon = average.minus_exact(t10);
        let mu = self
            .sum_uncertainty
            .scaled(1, 1 << (k - 1), 10, Rounding::HalfUp);
        let pu =
            previous
                .uncertainty
                .scaled(four_to(k - 1) - 1, four_to(k - 1), 10, Rounding::Down);
        let au = halved10(pu.add13(mu));
        let uncertainty = au.scaled(four_k, denominator, 10, Rounding::HalfUp);
        // The offsets of the Romberg columns (5).
        let t10_before = previous.average.round10();
        let change = t10.minus_exact(t10_before);
        let mut offsets = [Wide::ZERO; MAX_COLUMN];
        if k >= 2 {
            let c = average.minus_exact(previous.average).round10();
            offsets[0] = epsilon
                .plus_exact(c.scaled(1, 3, 13, Rounding::Down))
                .round10();
        }
        for (i, divisor) in (1..).zip(COLUMN_DIVISORS) {
            if usize::try_from(k).unwrap_or(0) >= i + 2 {
                let moved = change.add13(offsets[i - 1]).sub13(previous.offsets[i - 1]);
                offsets[i] = offsets[i - 1]
                    .plus_exact(moved.scaled(1, divisor, 13, Rounding::Down))
                    .round10();
            }
        }
        // The test (6).
        let width = self.width();
        let mut converged = None;
        if self.iteration >= FIRST_TESTED {
            let columns = usize::try_from(k - 2).unwrap_or(0).min(MAX_COLUMN);
            converged = (1..=columns).find(|&i| {
                let moved = change
                    .plus_exact(offsets[i - 1])
                    .minus_exact(previous.offsets[i - 1])
                    .abs();
                let ulp = t10
                    .plus_exact(offsets[i - 1])
                    .times_exact(width)
                    .unit_in_last_place();
                let half_ulp = HALF.times_exact(ulp);
                let limit = TOLERANCE
                    .times_exact(uncertainty.times_exact(width.abs()).plus_exact(half_ulp));
                moved.times_exact(width.abs()) <= limit
            });
        }
        let last_column = usize::try_from(k - 1).unwrap_or(0).min(MAX_COLUMN);
        if converged.is_some() || self.iteration >= MAX_ITERATIONS {
            let column = (converged.unwrap_or(MAX_COLUMN) + 1).min(last_column);
            let answer = self.answer(t10, offsets[column - 1], uncertainty);
            self.finished = Some(Integral {
                value: answer.value.to_real().value,
                uncertainty: answer.uncertainty.to_real().value,
                overflow: answer.overflow,
            });
            return;
        }
        // The approximation shown meanwhile is the answer of the highest column.
        let highest = if last_column == 0 {
            Wide::ZERO
        } else {
            offsets[last_column - 1]
        };
        self.approximation = self.answer(t10, highest, uncertainty).value.to_real().value;
        self.previous = Previous {
            average,
            uncertainty,
            offsets,
        };
        self.sum = Wide::ZERO;
        self.sum_uncertainty = Wide::ZERO;
        self.iteration += 1;
        self.node = 0;
    }

    /// Computes X and Y (7) from the average `t10` with the offset `d` and the
    /// uncertainty `uncertainty` of the average.
    fn answer(&self, t10: Wide, d: Wide, uncertainty: Wide) -> Answer {
        let width = self.width();
        let value = t10.add13(d).times_exact(width).trunc13().round10();
        let half_unit = if value.is_zero() {
            Wide::ZERO
        } else {
            Wide::from_parts(false, 5, value.leading_exp() - 10)
        };
        let mut y = uncertainty
            .times_exact(width.abs())
            .trunc13()
            .add13(half_unit)
            .round10();
        if !y.is_zero() && y.leading_exp() < -99 {
            y = Wide::ZERO;
        }
        let limit = Wide::from(Real::MAX);
        let clamp = |x: Wide| {
            let over = x.abs() > limit;
            let clamped = if over {
                Wide::from(if x.is_negative() {
                    -Real::MAX
                } else {
                    Real::MAX
                })
            } else {
                x
            };
            (clamped, over)
        };
        let (value, value_over) = clamp(value);
        let (uncertainty, y_over) = clamp(y);
        Answer {
            value,
            uncertainty,
            overflow: value_over || y_over,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn integrates_a_closure() {
        // The integral of x² from 0 to 3 is 9.
        let f = |x: Real| Real::from_f64(x.to_f64() * x.to_f64()).unwrap().value;
        let three = Real::from(3_u8);
        let mut integrator = Integrator::new(Real::ZERO, three, Digits::Fixed(4));
        let integral = loop {
            match integrator.status() {
                Step::Evaluate(x) => integrator.feed(f(x)),
                Step::Done(integral) => break integral,
            };
        };
        assert_eq!(integral.value.to_f64(), 9.0);
        assert!(integral.uncertainty.to_f64() < 1e-3);
    }

    fn real(x: f64) -> Real {
        Real::from_f64(x).unwrap().value
    }

    /// Integrates `f` over `a` to `b`, returning the integral, the nodes sampled and the
    /// finished integrator.
    fn integrate(
        f: impl Fn(f64) -> f64,
        a: f64,
        b: f64,
        digits: Digits,
    ) -> (Integral, Vec<f64>, Integrator) {
        let mut integrator = Integrator::new(real(a), real(b), digits);
        let mut nodes = Vec::new();
        loop {
            match integrator.status() {
                Step::Evaluate(x) => {
                    nodes.push(x.to_f64());
                    integrator.feed(real(f(x.to_f64())));
                }
                Step::Done(integral) => return (integral, nodes, integrator),
            }
        }
    }

    #[test]
    fn a_polynomial_is_exact() {
        // x from 0 to 3: x is a cubic in u, so the integrand is a polynomial of degree 5 in
        // u, which iteration 3 (7 nodes) with its extrapolations integrates exactly.
        let (integral, nodes, integrator) = integrate(|x| x, 0.0, 3.0, Digits::Fixed(4));
        assert_eq!(integral.value.to_f64(), 4.5);
        assert_eq!(nodes.len(), 7);
        assert_eq!(integrator.samples(), 7);
        assert!(integral.uncertainty.to_f64() > 0.0);
        assert_eq!(integrator.approximation(), integral.value);
        // After Done, nothing more is taken.
        let mut done = integrator.clone();
        assert_eq!(done.feed(Real::ONE), Step::Done(integral));
        assert_eq!(done.samples(), 7);
    }

    /// The integral of `f` over `a` to `b`, with the value, uncertainty and sample count.
    fn run(f: impl Fn(f64) -> f64, a: f64, b: f64, digits: Digits) -> (f64, f64, u32) {
        let (integral, _, integrator) = integrate(f, a, b, digits);
        (
            integral.value.to_f64(),
            integral.uncertainty.to_f64(),
            integrator.samples(),
        )
    }

    #[test]
    fn handbook_integrals_in_short_formats_do_not_stop_early() {
        // AFH p. 46: x e^-x over (10, 228) in SCI 0 shows 5.328E-4 ± 7.568E-5 (true value
        // 11 e^-10 = 4.994E-4, so the error is within the uncertainty).
        let (value, uncertainty, samples) =
            run(|x| x * (-x).exp(), 10.0, 228.0, Digits::Scientific(0));
        assert_eq!(format!("{value:.3e}"), "5.328e-4");
        assert_eq!(format!("{uncertainty:.3e}"), "7.568e-5");
        assert_eq!(samples, 31);
        assert!((value - 11.0 * (-10.0f64).exp()).abs() < uncertainty);
        // AFH pp. 102-107: e^(-t/2) (t/2)^4 over (3.25, 20.5) in SCI 4, exact 45.6024305.
        let (value, uncertainty, _) = run(
            |t| (-t / 2.0).exp() * (t / 2.0).powi(4),
            3.25,
            20.5,
            Digits::Scientific(4),
        );
        assert!((value - 45.602_430_5).abs() < uncertainty, "{value}");
        // AFH pp. 73-76: the contour integral along 1 + 6it in SCI 2 gives
        // ΔI = 7.87E-4 + 1.23E-3 i. Each part is an integral of its own, and both take
        // 31 samples.
        let contour = |t: f64| {
            let z = (1.0, 6.0 * t);
            let norm = z.0 * z.0 + z.1 * z.1;
            let den = (z.0 + z.0 / norm, z.1 - z.1 / norm);
            let magnitude = (-z.1).exp();
            let e = (magnitude * z.0.cos(), magnitude * z.0.sin());
            let d = den.0 * den.0 + den.1 * den.1;
            let q = (
                (e.0 * den.0 + e.1 * den.1) / d,
                (e.1 * den.0 - e.0 * den.1) / d,
            );
            (-6.0 * q.1, 6.0 * q.0)
        };
        let (re, re_uncertainty, re_samples) =
            run(|t| contour(t).0, 0.0, 1.0, Digits::Scientific(2));
        let (im, im_uncertainty, im_samples) =
            run(|t| contour(t).1, 0.0, 1.0, Digits::Scientific(2));
        assert_eq!((re_samples, im_samples), (31, 31));
        assert_eq!(format!("{re:.2}"), "-0.32");
        assert_eq!(format!("{im:.2}"), "0.38");
        assert_eq!(format!("{re_uncertainty:.2e}"), "7.87e-4");
        assert_eq!(format!("{im_uncertainty:.2e}"), "1.23e-3");
        assert!((re + 0.324_349_7).abs() < re_uncertainty);
        assert!((im - 0.382_053_0).abs() < im_uncertainty);
    }

    #[test]
    fn nodes_are_nested_and_never_at_the_limits() {
        // Iteration k adds 2^(k-1) nodes: 1, 2, 4, ...; the first is the middle.
        let (_, nodes, _) = integrate(|x| x.sin() / x, 0.0, 2.0, Digits::Fixed(4));
        assert_eq!(nodes[0], 1.0);
        assert!((nodes.len() + 1).is_power_of_two(), "{}", nodes.len());
        assert!(nodes.iter().all(|&x| x > 0.0 && x < 2.0));
        let mut sorted = nodes.clone();
        sorted.sort_by(f64::total_cmp);
        sorted.dedup();
        assert_eq!(sorted.len(), nodes.len(), "no node is sampled twice");
        // The nodes crowd toward the limits: u = -1/2 is at
        // x = 1 + (3(-1/2) - (-1/2)^3) / 2 = 0.3125, and u = 1/2 at 1.6875.
        assert_eq!(nodes[1], 0.3125);
        assert_eq!(nodes[2], 1.6875);
        // A polynomial of higher degree takes more iterations and is still exact.
        let (square, _, _) = integrate(|x| x * x, 0.0, 3.0, Digits::Fixed(4));
        assert_eq!(square.value.to_f64(), 9.0);
    }

    #[test]
    fn a_square_root_at_a_limit_is_integrated() {
        // The slope of √x is infinite at 0; the substitution turns it into a smooth
        // integrand.
        let (integral, _, _) = integrate(f64::sqrt, 0.0, 4.0, Digits::Scientific(7));
        let error = (integral.value.to_f64() - 16.0 / 3.0).abs();
        assert!(error < 1e-8, "{error}");
        assert!(error < integral.uncertainty.to_f64());
    }

    #[test]
    fn equal_limits_give_zero_without_a_sample() {
        let integrator = Integrator::new(real(5.0), real(5.0), Digits::Fixed(4));
        assert_eq!(
            integrator.status(),
            Step::Done(Integral {
                value: Real::ZERO,
                uncertainty: Real::ZERO,
                overflow: false
            })
        );
        assert_eq!(integrator.samples(), 0);
        assert_eq!(integrator.approximation(), Real::ZERO);
    }

    #[test]
    fn reversed_limits_negate_the_integral() {
        let (forward, forward_nodes, _) = integrate(f64::cos, 0.0, 2.0, Digits::Scientific(6));
        let (backward, backward_nodes, _) = integrate(f64::cos, 2.0, 0.0, Digits::Scientific(6));
        assert_eq!(backward.value.to_f64(), -forward.value.to_f64());
        assert_eq!(backward.uncertainty, forward.uncertainty);
        assert_eq!(forward_nodes.len(), backward_nodes.len());
        // The same nodes in the opposite order within an iteration.
        assert_eq!(forward_nodes[1], backward_nodes[2]);
        assert!(forward.uncertainty.to_f64() > 0.0);
    }

    #[test]
    fn narrow_intervals_sample_at_the_limits() {
        // Two neighbouring 10-digit numbers: every node rounds to one of them.
        let a = Real::from(1_000_000_000_u32);
        let b = a.next_up().unwrap();
        let mut integrator = Integrator::new(a, b, Digits::Fixed(4));
        let mut at_a = 0;
        let mut at_b = 0;
        while let Step::Evaluate(x) = integrator.status() {
            assert!(x == a || x == b, "{x}");
            at_a += usize::from(x == a);
            at_b += usize::from(x == b);
            integrator.feed(Real::ONE);
        }
        assert!(at_a > 0 && at_b > 0);
    }

    #[test]
    fn uncertainty_follows_the_digit_count() {
        // Constant 1 over 0 to 2: the weights sum to 2 and every sample has the same
        // uncertainty in FIX, 0.5·10^-n each.
        for n in -6..=9 {
            let (integral, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Fixed(n));
            // The integral of the sample uncertainties plus half a unit in the 10th digit of
            // the value 2.
            let expected = 10f64.powi(-i32::from(n)) + 5e-10;
            let u = integral.uncertainty.to_f64();
            assert!((u / expected - 1.0).abs() < 1e-8, "FIX {n}: {u}");
            assert_eq!(integral.value.to_f64(), 2.0);
        }
        // In SCI the exponent of f counts: 1 has m = 0, 0.01 has m = -2, and f = 0 has
        // m = 0.
        let (one, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Scientific(3));
        let (hundredth, _, _) = integrate(|_| 0.01, 0.0, 2.0, Digits::Scientific(3));
        let ratio = one.uncertainty.to_f64() / hundredth.uncertainty.to_f64();
        assert!((ratio - 100.0).abs() < 1e-6, "{ratio}");
        // f = 0 has the exponent -99, so its uncertainty is far below 1E-99 here.
        let (zero, _, _) = integrate(|_| 0.0, 0.0, 2.0, Digits::Scientific(3));
        assert_eq!(zero.value, Real::ZERO);
        assert_eq!(zero.uncertainty, Real::ZERO);
        // Counts outside -6 to 9 are limited.
        let (low, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Fixed(-100));
        let (six, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Fixed(-6));
        assert_eq!(low, six);
        let (high, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Scientific(100));
        let (nine, _, _) = integrate(|_| 1.0, 0.0, 2.0, Digits::Scientific(9));
        assert_eq!(high, nine);
    }

    #[test]
    fn more_digits_take_at_least_as_many_samples() {
        let samples = |digits| {
            integrate(|x| (4.0 * x - x.sin()).cos(), 0.0, PI, digits)
                .2
                .samples()
        };
        let counts: Vec<u32> = (0..=9).map(|n| samples(Digits::Scientific(n))).collect();
        assert!(counts.windows(2).all(|w| w[0] <= w[1]), "{counts:?}");
        assert!(counts[0] < counts[9], "{counts:?}");
        assert!(counts.iter().all(|n| (n + 1).is_power_of_two()));
    }

    #[test]
    fn the_approximation_is_updated_after_each_iteration() {
        let mut integrator = Integrator::new(real(0.0), real(PI), Digits::Scientific(6));
        let mut seen = vec![integrator.approximation()];
        while let Step::Evaluate(x) = integrator.status() {
            integrator.feed(real(x.to_f64().sin()));
            seen.push(integrator.approximation());
        }
        // Zero for the first sample, which completes iteration 1: A₁ = 4/3 T₁ = (4/3)·h·g.
        assert_eq!(seen[0], Real::ZERO);
        assert_ne!(seen[1], Real::ZERO);
        // It changes only when an iteration completes: after samples 1, 3, 7, ...
        let changes: Vec<usize> = (1..seen.len())
            .filter(|&i| seen[i] != seen[i - 1])
            .collect();
        assert!(
            changes.iter().all(|i| (i + 1).is_power_of_two()),
            "{changes:?}"
        );
        assert_eq!(*seen.last().unwrap(), integrator.approximation());
        assert_eq!(seen.last().unwrap().to_f64(), 2.0);
    }

    #[test]
    fn a_function_that_never_settles_stops_at_the_cap() {
        // A different value at every sample: three approximations never agree.
        let mut integrator = Integrator::new(real(0.0), real(1.0), Digits::Fixed(9));
        let mut n = 0u32;
        while let Step::Evaluate(_) = integrator.status() {
            n += 1;
            let wild = f64::from(n % 7) * 1000.0 - 3000.0;
            integrator.feed(real(wild));
        }
        assert_eq!(integrator.samples(), nodes_in_all());
        let Step::Done(integral) = integrator.status() else {
            panic!("not done");
        };
        // The uncertainty is the averaged one plus half a unit in the 10th digit.
        assert!(integral.uncertainty.to_f64() > 1e-9);
    }

    /// The samples of all [`MAX_ITERATIONS`] iterations.
    fn nodes_in_all() -> u32 {
        (1u32 << MAX_ITERATIONS) - 1
    }

    #[test]
    fn overflow_clamps_and_is_reported() {
        let big = Real::from_scaled(false, 9_999_999_999, 90);
        let (integral, _, _) = integrate(|_| 9.9e99, 0.0, big.to_f64(), Digits::Fixed(4));
        assert!(integral.overflow);
        assert_eq!(integral.value.to_f64(), 9.999_999_999e99);
        let (small, _, _) = integrate(|_| 1.0, 0.0, 1.0, Digits::Fixed(4));
        assert!(!small.overflow);
    }

    /// The 10-digit number `mantissa × 10^exp10`.
    fn digits(mantissa: u64, exp10: i32) -> Real {
        Real::from_scaled(false, mantissa, exp10)
    }

    /// Integrates `f` over `a` to `b` with 10-digit arithmetic for the function, as the
    /// calculator does: returns the integral, the nodes and the finished integrator.
    fn integrate_real(
        f: impl Fn(Real) -> Real,
        a: Real,
        b: Real,
        digits: Digits,
    ) -> (Integral, Vec<Real>, Integrator) {
        let mut integrator = Integrator::new(a, b, digits);
        let mut nodes = Vec::new();
        loop {
            match integrator.status() {
                Step::Evaluate(x) => {
                    nodes.push(x);
                    integrator.feed(f(x));
                }
                Step::Done(integral) => return (integral, nodes, integrator),
            }
        }
    }

    fn square(x: Real) -> Real {
        x.times(x).value
    }

    fn cube(x: Real) -> Real {
        x.times(square(x)).value
    }

    // The next four tests pin values found with the HP-15C ROM in a simulator
    // (2026-12-14): the integrals of x² and x³ keyed in as `g x²` and `ENTER ENTER × ×`.

    #[test]
    fn a_high_node_is_mirrored_from_the_unrounded_low_node() {
        // x³ over 1 to 2 in FIX 7. Node 21 is a high node: mirroring the rounded low node
        // would give 1.726745605, the calculator takes 1.726745606.
        let (integral, nodes, integrator) =
            integrate_real(cube, Real::ONE, digits(2, 0), Digits::Fixed(7));
        assert_eq!(nodes[20], digits(1_726_745_606, -9));
        assert_eq!(integrator.samples(), 31);
        assert_eq!(integral.value, digits(3_750_000_000, -9));
        assert_eq!(integral.uncertainty, digits(5_050_000_001, -17));
    }

    #[test]
    fn the_uncertainty_sum_is_a_10_digit_register() {
        // x² over 0 to 2 in ENG 5: with the sum kept to 13 digits, the last digit of Y
        // would be 8, not 0.
        let (integral, _, integrator) =
            integrate_real(square, Real::ZERO, digits(2, 0), Digits::Scientific(5));
        assert_eq!(integrator.samples(), 31);
        assert_eq!(integral.value, digits(2_666_666_667, -9));
        assert_eq!(integral.uncertainty, digits(5_550_326_450, -15));
    }

    #[test]
    fn the_first_converged_column_ends_the_integration() {
        // x³ over 0 to 1 in SCI 6 stops after 31 samples, at the first column whose
        // change since the previous row is within 3·(ΔT + ½ ulp).
        let (integral, _, integrator) =
            integrate_real(cube, Real::ZERO, Real::ONE, Digits::Scientific(6));
        assert_eq!(integrator.samples(), 31);
        assert_eq!(integral.value, digits(2_500_000_000, -10));
        assert_eq!(integral.uncertainty, digits(2_760_270_807, -17));
    }

    #[test]
    fn the_limits_are_added_with_the_firmware_add() {
        // f = 1 over -1.738599150E-41 to -3.958888631E-11 in FIX 1: b − a drops a, whose
        // leading digit is 30 places below b's, so Y = 1.979444321E-12, not …320.
        let a = Real::from_scaled(true, 1_738_599_150, -50);
        let b = Real::from_scaled(true, 3_958_888_631, -20);
        let (integral, _, integrator) = integrate_real(|_| Real::ONE, a, b, Digits::Fixed(1));
        assert_eq!(integrator.samples(), 7);
        assert_eq!(integral.uncertainty, digits(1_979_444_321, -21));
    }

    #[test]
    fn a_zero_function_has_the_uncertainty_of_the_exponent_minus_99() {
        // f = 0 over 0 to 1E5: 7 samples, X = 0, and Y = 0.5·10^(-99 - n)·1E5 in SCI n and
        // ENG n. In FIX 4 every sample has 0.5E-4, so Y = 5.
        let width = digits(1, 5);
        let y = |digits| {
            let (integral, _, integrator) =
                integrate_real(|_| Real::ZERO, Real::ZERO, width, digits);
            assert_eq!(integrator.samples(), 7);
            assert_eq!(integral.value, Real::ZERO);
            integral.uncertainty
        };
        assert_eq!(y(Digits::Scientific(3)), digits(5_000_000_000, -107));
        assert_eq!(y(Digits::Scientific(2)), digits(5_000_000_000, -106));
        assert_eq!(y(Digits::Fixed(4)), digits(5_000_000_000, -9));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_halted_integrator_round_trips_and_a_bad_state_is_rejected() {
        // After 4 samples: iteration 3, with the low node of its first pair taken.
        let mut integrator = Integrator::new(real(0.0), real(PI), Digits::Scientific(3));
        for _ in 0..4 {
            if let Step::Evaluate(x) = integrator.status() {
                integrator.feed(real(x.to_f64().sin()));
            }
        }
        let json = serde_json::to_string(&integrator).unwrap();
        assert!(json.contains("\"node\":1,\"low\":{"), "{json}");
        assert!(json.contains("\"sum\":\"0E0\""), "{json}");
        let back: Integrator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, integrator);
        // The state continues exactly where it was.
        let (mut a, mut b) = (integrator.clone(), back);
        while let (Step::Evaluate(x), Step::Evaluate(y)) = (a.status(), b.status()) {
            assert_eq!(x, y);
            a.feed(real(x.to_f64().sin()));
            b.feed(real(y.to_f64().sin()));
        }
        assert_eq!(a.status(), b.status());
        assert!(matches!(a.status(), Step::Done(_)));

        let bad = |old: &str, new: &str| {
            let tampered = json.replace(old, new);
            assert_ne!(tampered, json, "{old}");
            assert!(
                serde_json::from_str::<Integrator>(&tampered).is_err(),
                "{new}"
            );
        };
        bad("\"iteration\":3", "\"iteration\":0");
        bad("\"iteration\":3", "\"iteration\":17");
        bad("\"node\":1", "\"node\":4");
        bad("\"samples\":4", "\"samples\":5");
        bad("\"Scientific\":3", "\"Scientific\":10");
        bad("\"Scientific\":3", "\"Scientific\":-7");
        // A held function value belongs to a high node only.
        bad("\"node\":1", "\"node\":2,\"x\":1");
        let without_low = json.replace(
            &json[json.find("\"low\":{").unwrap()..json.find(",\"sum\"").unwrap()],
            "\"low\":null",
        );
        assert!(serde_json::from_str::<Integrator>(&without_low).is_err());
        // A number must be text such as 12E-3 of at most 14 digits, within ±1000.
        for text in [
            "0.5",
            "5",
            "E5",
            "+5E0",
            "1E1001",
            "1E-2147483648",
            "0E-2147483648",
            "123456789012345E0",
            "-E3",
        ] {
            bad("\"sum\":\"0E0\"", &format!("\"sum\":\"{text}\""));
        }
        bad("\"sum\":\"0E0\"", "\"sum\":0");
        assert!(
            serde_json::from_str::<Integrator>(
                &json.replace("\"sum\":\"0E0\"", "\"sum\":\"-5E-3\"")
            )
            .is_ok()
        );
        // An offset in a column the previous iteration did not fill: iteration 3 has
        // filled column 1 only.
        bad("\"0E0\",\"0E0\"]", "\"0E0\",\"1E0\"]");
        // Equal limits have no integration to run.
        let equal = Integrator::new(real(1.0), real(1.0), Digits::Fixed(4));
        let json = serde_json::to_string(&equal).unwrap();
        assert!(serde_json::from_str::<Integrator>(&json).is_ok());
        let running = json.replace("\"finished\":{", "\"finished\":null,\"was\":{");
        assert!(serde_json::from_str::<Integrator>(&running).is_err());
    }
}
