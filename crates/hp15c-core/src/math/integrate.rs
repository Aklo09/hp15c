//! The numerical integration behind ∫ (`f × label`), as a state machine that does not
//! know about the calculator.
//!
//! An [`Integrator`] is given the limits and the display digit count. It names the x at
//! which the function must be evaluated ([`Integrator::status`]), takes the function
//! value ([`Integrator::feed`]) and returns the next x or the final [`Integral`]. The
//! caller owns the function, so the same machine runs a user's program on the calculator
//! and a Rust closure in a test.
//!
//! The method follows Owner's Handbook Appendix E (pp. 240-248), Advanced Functions
//! Handbook p. 41 and Kahan's article (HP Journal, August 1980, p. 26). The details that
//! those leave open were fitted to measurements on an original HP-15C (`docs/measurements.md`),
//! so the integrals, uncertainties and sample counts agree with the calculator's
//! to the digits listed under "Fit" below:
//!
//! 1. **Substitution.** x = m + h(3u − u³)/2 with m = (a + b)/2 and h = (b − a)/2 maps u
//!    in [−1, 1] to [a, b]. The integrand in u, f(x)·h·(3/2)(1 − u²), is zero at both
//!    ends, so the ends are never sampled.
//! 2. **Iterations.** Iteration k samples the 2ᵏ − 1 nodes u = −1 + j·2^(1−k) (j = 1 to
//!    2ᵏ − 1). Every second one was sampled before, so iteration k evaluates only the
//!    2^(k−1) new nodes. Iteration 0 has no nodes and its average is 0.
//! 3. **Averages.** Tₖ is the weighted average of the samples so far: the sum of
//!    w·f over all nodes divided by the sum of the weights w = (3/2)(1 − u²), times
//!    b − a. The weights are normalized, so a constant integrand gives its exact integral
//!    at every iteration (Kahan's "averages").
//! 4. **Extrapolation.** The Romberg table is R(k, 0) = Tₖ and
//!    R(k, i) = R(k, i−1) + (R(k, i−1) − R(k−1, i−1)) / (4ⁱ − 1), but only the columns 0
//!    to 3 are used.
//! 5. **Termination.** From iteration 3 on, row k is searched for the first column i from
//!    2 to 3 whose correction c = |R(k, i) − R(k, i−1)| satisfies 4ⁱ·c ≤
//!    [`TOLERANCE_FACTOR`] times the uncertainty ΔTₖ below, or is at most one unit in the
//!    10th digit of R(k, i). That is c ≤ 3.5/16·ΔTₖ (about 0.22·ΔTₖ) in column 2 and
//!    3.5/64·ΔTₖ (about 0.055·ΔTₖ) in column 3. The quantity 4ⁱ·c is the distance
//!    |R(k, i) − R(k−1, i−1)| between the new value and the one it extrapolates from, so
//!    the test compares successive approximations. Column 1
//!    is never accepted: one correction agreeing by accident, as it can when f changes
//!    sign, proves nothing. The integral is R(k, i). After [`MAX_ITERATIONS`] iterations
//!    the integration ends with R(k, 3) anyway.
//! 6. **Uncertainty.** Every sample gives the rounding error δ(x) of a value displayed
//!    with n digits: 0.5·10⁻ⁿ in FIX n, and 0.5·10^(m − n) in SCI n or ENG n, where m is
//!    the exponent of f(x) (0 for f(x) = 0) (Owner's Handbook pp. 245-248). The
//!    uncertainty ΔTₖ is the same average of the δ samples, times |b − a|. The result's
//!    uncertainty is ΔTₖ plus half a unit in the 10th digit of the integral.
//!
//! # Fit
//!
//! Against the sixteen measured runs (`docs/measurements.md`), with a 10-digit function,
//! every sample count agrees, and so does every X
//! digit except the last one of run 8. Every Y digit agrees except the last one in five runs
//! (4, 6, 7, 9 and 14), where the calculator's value is 1 or 2 units higher (probably its
//! 13-digit sums against this model's `f64`). The factor of the convergence test is only
//! fixed to the range given at [`TOLERANCE_FACTOR`]. Three integrals printed in the
//! Advanced Functions Handbook also agree: x·e⁻ˣ over (10, 228) in SCI 0 (5.328E-4 ±
//! 7.568E-5, p. 46) and the contour integral in SCI 2 (ΔI = 7.87E-4 + 1.23E-3 i, p. 76),
//! to every digit printed, and the integral of p. 107 in SCI 4 is within its
//! uncertainty of the true value.
//!
//! Every x handed out is a 10-digit [`Real`], rounded from a value computed to near
//! `f64` precision, so a node that rounds to a limit is evaluated there. Sums are kept in
//! `f64`, which has more than the 13 significant digits of the HP-15C's integrator.
//!
//! With the `serde` feature, every `f64` of the saved state is written as the 16 lowercase
//! hex digits of its bit pattern (`"3ff0000000000000"` for 1.0), so that any JSON parser
//! reloads it exactly; a decimal float can be read back one unit in the last place off.

use crate::number::Real;

/// The most iterations: 2¹⁶ − 1 = 65 535 samples. Beyond it the integration ends with
/// whatever it has. *Unverified*: the Handbook gives no limit.
pub const MAX_ITERATIONS: u8 = 16;

/// The smallest digit count that is told apart: `FIX I` and the like with a more negative
/// I count as this (Owner's Handbook p. 247).
pub const MIN_DIGITS: i8 = -6;

/// The largest digit count, from `FIX 9`, `SCI 9` and `ENG 9`.
pub const MAX_DIGITS: i8 = 9;

/// The first iteration that can end the integration. The calculator never stops after
/// fewer than 7 samples (measured).
const FIRST_TESTED: u8 = 3;

/// The last Romberg column that is used.
const MAX_COLUMN: usize = 3;

/// The first Romberg column that can end the integration: a single correction in column 1
/// can agree by accident.
const FIRST_TESTED_COLUMN: usize = 2;

/// Column i is accepted when 4ⁱ times its correction is at most this multiple of the
/// uncertainty. Fitted: the sixteen measured runs and the Handbook integrals of AFH pp. 46
/// and 76 allow 2.9 up to, not including, 4.02 (from 4.02 run 9 stops after fewer samples;
/// below 2.9 the second piece of p. 46 takes another iteration), and the middle, 3.5, is
/// used.
pub const TOLERANCE_FACTOR: f64 = 3.5;

/// 4ⁱ for the Romberg columns i = 0 to [`MAX_COLUMN`].
const COLUMN_SCALE: [f64; MAX_COLUMN + 1] = [1.0, 4.0, 16.0, 64.0];

/// How the display format sets the uncertainty of each sample, with the digit count n
/// from [`MIN_DIGITS`] to [`MAX_DIGITS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Digits {
    /// FIX n: an absolute uncertainty of 0.5·10⁻ⁿ in every sample.
    Fixed(i8),
    /// SCI n or ENG n: a relative uncertainty, 0.5·10^(m − n) for a sample with exponent m.
    Scientific(i8),
}

impl Digits {
    /// The digit count, from [`MIN_DIGITS`] to [`MAX_DIGITS`].
    pub fn count(self) -> i8 {
        match self {
            Digits::Fixed(n) | Digits::Scientific(n) => n,
        }
    }

    /// The same format with the count limited to [`MIN_DIGITS`] to [`MAX_DIGITS`].
    fn clamped(self) -> Digits {
        let n = self.count().clamp(MIN_DIGITS, MAX_DIGITS);
        match self {
            Digits::Fixed(_) => Digits::Fixed(n),
            Digits::Scientific(_) => Digits::Scientific(n),
        }
    }

    /// The uncertainty of a sample with the value `f`.
    fn uncertainty_of(self, f: Real) -> f64 {
        let exponent = match self {
            Digits::Fixed(_) => 0,
            Digits::Scientific(_) if f.is_zero() => 0,
            Digits::Scientific(_) => i32::from(f.exponent()),
        };
        0.5 * 10f64.powi(exponent - i32::from(self.count()))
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
    /// Whether the value or the uncertainty was too large and was clamped to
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

/// The integration: feed it function values, and it says where to sample next.
///
/// With the `serde` feature, every `f64` is saved as 16 lowercase hex digits of its bit
/// pattern. Deserializing fails on a state that cannot occur:
///
/// - an `f64` that is not exactly 16 such digits, or is not finite;
/// - an iteration or node outside the range;
/// - a sample count that disagrees with the iteration and node;
/// - a table row with a nonzero entry past those the iteration has filled (negative zero
///   counts as nonzero, so that equal states save to equal text);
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
    /// The sums over all samples so far of w·f, of w·δ and of w.
    #[cfg_attr(feature = "serde", serde(serialize_with = "bits::serialize"))]
    sum: f64,
    #[cfg_attr(feature = "serde", serde(serialize_with = "bits::serialize"))]
    sum_uncertainty: f64,
    #[cfg_attr(feature = "serde", serde(serialize_with = "bits::serialize"))]
    sum_weight: f64,
    /// The last row of the Romberg table, R(k − 1, 0) to R(k − 1, min(k − 1, 3)) for
    /// iteration k. The entries after those are 0.0.
    #[cfg_attr(feature = "serde", serde(serialize_with = "bits::serialize_row"))]
    row: [f64; MAX_COLUMN + 1],
    /// The latest completed approximation: the last used column R(k − 1, min(k − 1, 3)) of
    /// the row, whether or not the row had converged.
    #[cfg_attr(feature = "serde", serde(serialize_with = "bits::serialize"))]
    approximation: f64,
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
    #[serde(deserialize_with = "bits::deserialize")]
    sum: f64,
    #[serde(deserialize_with = "bits::deserialize")]
    sum_uncertainty: f64,
    #[serde(deserialize_with = "bits::deserialize")]
    sum_weight: f64,
    #[serde(deserialize_with = "bits::deserialize_row")]
    row: [f64; MAX_COLUMN + 1],
    #[serde(deserialize_with = "bits::deserialize")]
    approximation: f64,
    samples: u32,
    finished: Option<Integral>,
}

/// The saved form of an `f64`: the 16 lowercase hex digits of its bit pattern.
#[cfg(feature = "serde")]
mod bits {
    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    /// The number of hex digits in the saved form.
    const DIGITS: usize = 16;

    fn encode(x: f64) -> String {
        format!("{:016x}", x.to_bits())
    }

    fn decode(text: &str) -> Result<f64, String> {
        let valid = text.len() == DIGITS
            && text
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
        if !valid {
            return Err(format!(
                "{text:?} is not {DIGITS} lowercase hex digits of an f64 bit pattern"
            ));
        }
        u64::from_str_radix(text, 16)
            .map(f64::from_bits)
            .map_err(|e| e.to_string())
    }

    pub fn serialize<S: Serializer>(x: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&encode(*x))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        decode(&String::deserialize(deserializer)?).map_err(D::Error::custom)
    }

    pub fn serialize_row<S: Serializer>(
        row: &[f64; super::MAX_COLUMN + 1],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // An array, as `deserialize_row` reads it.
        row.map(encode).serialize(serializer)
    }

    pub fn deserialize_row<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[f64; super::MAX_COLUMN + 1], D::Error> {
        let texts = <[String; super::MAX_COLUMN + 1]>::deserialize(deserializer)?;
        let mut row = [0.0; super::MAX_COLUMN + 1];
        for (x, text) in row.iter_mut().zip(&texts) {
            *x = decode(text).map_err(D::Error::custom)?;
        }
        Ok(row)
    }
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
        if v.row
            .iter()
            .skip(usize::from(v.iteration))
            .any(|x| x.to_bits() != 0)
        {
            return Err(format!(
                "a table row in iteration {} has a value past column {}",
                v.iteration,
                v.iteration - 1
            ));
        }
        let finite = v.row.iter().all(|x| x.is_finite())
            && [v.sum, v.sum_uncertainty, v.sum_weight, v.approximation]
                .iter()
                .all(|x| x.is_finite());
        if !finite {
            return Err("a sum or table value is not finite".to_string());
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
            sum: v.sum,
            sum_uncertainty: v.sum_uncertainty,
            sum_weight: v.sum_weight,
            row: v.row,
            approximation: v.approximation,
            samples: v.samples,
            finished: v.finished,
        })
    }
}

/// The new nodes of iteration `k`: 2^(k−1).
fn nodes_in(k: u8) -> u32 {
    1u32 << (k - 1)
}

/// The nodes of iterations 1 to `k`: 2ᵏ − 1.
#[cfg(feature = "serde")]
fn nodes_through(k: u8) -> u32 {
    (1u32 << k) - 1
}

/// A finite `f64` as a [`Real`], with the overflow flag.
fn to_real(x: f64) -> (Real, bool) {
    match Real::from_f64(x) {
        Ok(a) => (a.value, a.overflow),
        Err(_) => (Real::ZERO, false),
    }
}

/// One unit in the 10th significant digit of `x`, or 0 for 0.
fn unit_in_last_place(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let (rounded, _) = to_real(x);
    10f64.powi(i32::from(rounded.exponent()) - 9)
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
            sum: 0.0,
            sum_uncertainty: 0.0,
            sum_weight: 0.0,
            // Iteration 0 has no nodes: its average is 0.
            row: [0.0; MAX_COLUMN + 1],
            approximation: 0.0,
            samples: 0,
            finished,
        }
    }

    /// What to do now: the x to evaluate next, or the result if the integration is over.
    pub fn status(&self) -> Step {
        match self.finished {
            Some(integral) => Step::Done(integral),
            None => Step::Evaluate(self.node_x()),
        }
    }

    /// The limits a and b the integration was started with.
    pub fn limits(&self) -> (Real, Real) {
        (self.a, self.b)
    }

    /// How many function values the integrator has taken.
    #[cfg(test)]
    pub fn samples(&self) -> u32 {
        self.samples
    }

    /// The latest completed approximation, or 0 before the first iteration is done; the
    /// final value once the integration is over.
    pub fn approximation(&self) -> Real {
        match self.finished {
            Some(integral) => integral.value,
            None => to_real(self.approximation).0,
        }
    }

    /// Takes f at the x that [`Integrator::status`] named and returns the next x or the
    /// result. After [`Step::Done`], further calls return the same result and take
    /// nothing.
    pub fn feed(&mut self, f: Real) -> Step {
        if self.finished.is_some() {
            return self.status();
        }
        let weight = self.node_weight();
        self.sum += f.to_f64() * weight;
        self.sum_uncertainty += self.digits.uncertainty_of(f) * weight;
        self.sum_weight += weight;
        self.samples += 1;
        self.node += 1;
        if self.node >= nodes_in(self.iteration) {
            self.finish_iteration();
        }
        self.status()
    }

    /// The distance 1 + u of the next node from the lower end, in u: the odd multiple
    /// j·2^(1−k) of the step, exact in `f64`.
    fn node_t(&self) -> f64 {
        let j = f64::from(2 * self.node + 1);
        j * 0.5f64.powi(i32::from(self.iteration) - 1)
    }

    /// The weight (3/2)(1 − u²) of the next node.
    fn node_weight(&self) -> f64 {
        let t = self.node_t();
        1.5 * t * (2.0 - t)
    }

    /// The x of the next node, as a 10-digit number.
    ///
    /// x = a + h(1 + w) with w = (3u − u³)/2, and 1 + w = t²(3 − t)/2 for t = 1 + u. Below
    /// the middle it is computed from a, above from b with the mirror image, so a node
    /// close to a limit keeps its relative distance from it.
    fn node_x(&self) -> Real {
        let (a, b) = (self.a.to_f64(), self.b.to_f64());
        let h = (b - a) / 2.0;
        let t = self.node_t();
        let x = if t <= 1.0 {
            a + h * (t * t * (3.0 - t) / 2.0)
        } else {
            let s = 2.0 - t;
            b - h * (s * s * (3.0 - s) / 2.0)
        };
        to_real(x).0
    }

    /// Completes iteration k: the new average, the new row of the table and the test for
    /// the end.
    fn finish_iteration(&mut self) {
        let k = self.iteration;
        let width = self.b.to_f64() - self.a.to_f64();
        let average = self.sum / self.sum_weight * width;
        let uncertainty = (self.sum_uncertainty / self.sum_weight * width).abs();
        // Column i of the new row is the correction of column i − 1 by its distance from
        // the same column of the old row. Only the columns up to `columns` are used.
        let columns = usize::from(k).min(MAX_COLUMN);
        let mut row = [0.0; MAX_COLUMN + 1];
        let [first, rest @ ..] = &mut row;
        *first = average;
        let (mut left, mut previous) = (average, average);
        let corrected = rest
            .iter_mut()
            .zip(&self.row)
            .zip(COLUMN_SCALE.iter().skip(1))
            .take(columns);
        for ((cell, above), scale) in corrected {
            previous = left;
            left += (left - above) / (scale - 1.0);
            *cell = left;
        }
        // `left` is now R(k, columns) and `previous` R(k, columns − 1).
        let converged = row
            .windows(2)
            .zip(COLUMN_SCALE.iter().skip(1))
            .enumerate()
            .find_map(|(j, (pair, scale))| {
                let i = j + 1;
                let &[before, value] = pair else {
                    return None;
                };
                if !(FIRST_TESTED_COLUMN..=columns).contains(&i) {
                    return None;
                }
                let limit = TOLERANCE_FACTOR * uncertainty / scale;
                let correction = (value - before).abs();
                (correction <= limit.max(unit_in_last_place(value))).then_some(value)
            });
        self.approximation = left;
        if let Some(value) = converged.filter(|_| k >= FIRST_TESTED) {
            self.finish(value, uncertainty);
        } else if k >= MAX_ITERATIONS {
            let spread = (left - previous).abs();
            self.finish(left, uncertainty.max(spread));
        } else {
            self.row = row;
            self.iteration = k + 1;
            self.node = 0;
        }
    }

    /// Ends the integration with `value` and the averaged uncertainty `uncertainty`, to
    /// which half a unit in the 10th digit of the value is added.
    fn finish(&mut self, value: f64, uncertainty: f64) {
        let total = uncertainty + 0.5 * unit_in_last_place(value);
        let (value, overflow_value) = to_real(value);
        let (uncertainty, overflow_uncertainty) = to_real(total);
        self.finished = Some(Integral {
            value,
            uncertainty,
            overflow: overflow_value || overflow_uncertainty,
        });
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
        let three = Real::from_scaled(false, 3, 0);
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
        // ΔI = 7.87E-4 + 1.23E-3 i. Each part is an integral of its own. Both need
        // 31 samples: the real part must not stop at iteration 4 on column 3's
        // correction of 0.22 uncertainties, nor the imaginary part at iteration 3 on
        // column 1's accidental 0.1.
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
        let a = Real::from_scaled(false, 1_000_000_000, 0);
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
        let (zero, _, _) = integrate(|_| 0.0, 0.0, 2.0, Digits::Scientific(3));
        // Same samples uncertainty; only the half unit of the value's last digit is absent.
        let difference = one.uncertainty.to_f64() - zero.uncertainty.to_f64();
        assert!((difference - 5e-10).abs() < 1e-15, "{difference}");
        assert_eq!(zero.value, Real::ZERO);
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
        // The uncertainty includes the disagreement among the last three.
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

    #[cfg(feature = "serde")]
    #[test]
    fn a_halted_integrator_round_trips_and_a_bad_state_is_rejected() {
        let mut integrator = Integrator::new(real(0.0), real(PI), Digits::Scientific(3));
        for _ in 0..5 {
            if let Step::Evaluate(x) = integrator.status() {
                integrator.feed(real(x.to_f64().sin()));
            }
        }
        let json = serde_json::to_string(&integrator).unwrap();
        let back: Integrator = serde_json::from_str(&json).unwrap();
        // The state continues exactly where it was.
        let (mut a, mut b) = (integrator.clone(), back);
        while let (Step::Evaluate(x), Step::Evaluate(y)) = (a.status(), b.status()) {
            assert_eq!(x, y);
            a.feed(real(x.to_f64().sin()));
            b.feed(real(y.to_f64().sin()));
        }
        assert_eq!(a.status(), b.status());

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
        bad("\"node\":2", "\"node\":4");
        bad("\"samples\":5", "\"samples\":6");
        bad("\"Scientific\":3", "\"Scientific\":10");
        bad("\"Scientific\":3", "\"Scientific\":-7");
        // Values are saved as bit patterns: 1.0 is "3ff0000000000000".
        let one = serde_json::to_string(&Integrator {
            sum: 1.0,
            ..integrator.clone()
        })
        .unwrap();
        assert!(one.contains("\"sum\":\"3ff0000000000000\""), "{one}");
        // Anything but exactly 16 lowercase hex digits is rejected.
        let sum_of = |text: &str| {
            let start = json.find("\"sum\":\"").unwrap() + 7;
            format!("{}{text}{}", &json[..start], &json[start + 16..])
        };
        assert!(serde_json::from_str::<Integrator>(&sum_of("3ff0000000000000")).is_ok());
        for text in [
            "3FF0000000000000",
            "3ff000000000000",
            "3ff00000000000000",
            "+ff0000000000000",
            "3ff000000000000g",
            "                ",
        ] {
            let tampered = sum_of(text);
            let error = serde_json::from_str::<Integrator>(&tampered).unwrap_err();
            assert!(error.to_string().contains("hex digits"), "{text}: {error}");
        }
        // A bit pattern that is not finite (infinity, NaN), and a JSON number or null.
        for text in ["7ff0000000000000", "7ff8000000000000"] {
            let error = serde_json::from_str::<Integrator>(&sum_of(text)).unwrap_err();
            assert!(error.to_string().contains("not finite"), "{text}: {error}");
        }
        let tampered = json.replace("\"sum\":\"", "\"sum\":null,\"x\":\"");
        assert!(serde_json::from_str::<Integrator>(&tampered).is_err());
        let tampered = json.replace("\"sum\":\"", "\"sum\":1.0,\"x\":\"");
        assert!(serde_json::from_str::<Integrator>(&tampered).is_err());
        // A table row of the wrong length, and one with a value past the iteration's
        // (iteration 3 fills 3 of its 4 entries).
        let row = json.find("\"row\":[").unwrap();
        let tampered = format!(
            "{}\"row\":[\"0000000000000000\",{}",
            &json[..row],
            &json[row + 7..]
        );
        assert!(serde_json::from_str::<Integrator>(&tampered).is_err());
        let end = json[row..].find(']').unwrap() + row;
        // 1.0 there, and negative zero, which would otherwise save to different text.
        for text in ["3ff0000000000000", "8000000000000000"] {
            let tampered = format!("{}\"{text}\"{}", &json[..end - 18], &json[end..]);
            let error = serde_json::from_str::<Integrator>(&tampered).unwrap_err();
            assert!(error.to_string().contains("past column"), "{text}: {error}");
        }
        // Equal limits have no integration to run.
        let equal = Integrator::new(real(1.0), real(1.0), Digits::Fixed(4));
        let json = serde_json::to_string(&equal).unwrap();
        assert!(serde_json::from_str::<Integrator>(&json).is_ok());
        let running = json.replace("\"finished\":{", "\"finished\":null,\"was\":{");
        assert!(serde_json::from_str::<Integrator>(&running).is_err());
    }
}
