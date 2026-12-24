//! The root search behind SOLVE (`f ÷ label`), as a state machine that does not know
//! about the calculator.
//!
//! A [`Solver`] is given two estimates. It names the x at which the function must be
//! evaluated ([`Solver::pending`]), takes the function value ([`Solver::feed`]) and
//! returns the next x or the final [`Solution`]. The caller owns the function, so the
//! same machine runs a user's program on the calculator and a Rust closure in a test.
//!
//! The search is the HP-15C's own, as worked out from the original firmware run in a
//! simulator. Given the firmware's f values, it reproduces every x of 179 logged runs,
//! and a model of the same rules matches 1440 random runs (`docs/known-differences.md`
//! lists what is left). Complex mode searches the real axis the same way. The arithmetic
//! is the firmware's (see [`wide`](super::wide)): a step is computed in 13 digits, cut
//! toward zero, and every number the firmware keeps (x, f, a step, a ratio) is rounded
//! half away from zero to 10 digits, so a [`Real`] stands for a stored number and a
//! [`Wide`] for an intermediate one.
//!
//! # The search
//!
//! The first two calls are the estimates. A single estimate (both equal) is called twice:
//! first at x moved away from zero by 1000 units of its last digit (1E−7 for 0), then at x
//! itself.
//!
//! **Before a sign change** (all f of one sign) the search keeps the newest point A, the
//! point B with the smallest |f| of the older ones and, once there are three, a guard C,
//! the next best.
//!
//! - *Secant step*, when there is no guard or |f(A)| < |f(B)|: from the point m with the
//!   smaller |f| (B on a tie) towards the other, o. With q = f(m) × 1.000000001 /
//!   (f(m) − f(o)) rounded to 10 digits, x = m + (o − m) q, then × (1 + 1E−9 w) with w = 1
//!   if the step moves away from zero (also across it) and w = −0.1 otherwise. When
//!   |1 − f(o)/f(m)| ≤ 0.01 the secant is almost flat and q = −100 (a *flat jump*).
//!   A result equal to m (no progress) is replaced by the reflection of o about m,
//!   m − (o − m).
//! - *Parabola step*, when the guard exists and B has the smallest |f|: the vertex of the
//!   parabola through A, B and C, or the midpoint of A and B if the parabola is degenerate
//!   or its vertex is A or B. If the midpoint is A or B there is no new x and SOLVE gives up
//!   with Error 8.
//! - *Patience:* a [`Patience`] starts at 3. After a secant step (not a parabola step) it
//!   goes up by one if the new point has a smaller |f| than every earlier one or the
//!   other sign, and down by one otherwise; SOLVE gives up with Error 8 when it would go
//!   below 0. A sign change or an f of 0 ends this phase, and the patience stops mattering.
//!
//! **After a sign change** the search keeps A (newest), B (the point it is paired with,
//! usually the previous A) and the opposite-sign partner P of A: B if its f has the sign
//! opposite to A's, else the guard C. The step is a secant from A towards P,
//! x = A + w / (1 − f′/f(A) + 1E−9) with w = P − A, rounded to 10 digits, where f′ is the
//! stored f of P:
//!
//! - P = B: f′ = f(B).
//! - P = C: f′ = r′ f(A), with r = 1 + q u, q = (C − A)/(A − B), u = 1 − f(B)/f(A) and q u
//!   and r rounded to 10 digits (r is the line through A and B, at C, divided by f(A)).
//!   For r ≥ 0 the line misses C and r′ = −(r + 0.001)/(1 + r). For −0.001 < r < 0 r is
//!   first replaced by −r (r = −0.001 itself is not). For r < −1000 r′ = −1000, which
//!   makes the least step w/1001. Otherwise r′ = r.
//! - A result equal to A moves one unit of the last digit towards P; if that is P there is
//!   no new x. A result equal to P when P is B moves one unit towards A (if that is A there
//!   is no new x) and is a *swap*. A result equal to C (when P is C) is evaluated again.
//!   One unit towards zero from a power of ten is the unit of the smaller numbers (10 gives
//!   9.999999999; seen in the firmware: the last step of the Owner's Handbook discontinuity,
//!   pp. 227-229, goes from 10 to 9.999999999).
//!
//! The next state is A' = the new point, B' = the old A and C' = P with the f the step used
//! for it (for P = B, its f). After a swap B' = P and C' = the old A, whatever f the new
//! point has: the firmware sets these registers before it evaluates the point.
//!
//! The search ends when f is 0 (X = Y = x, Z = 0), or when the next step has no new x. An
//! adjacent partner alone does not end it: a step that rounds onto an adjacent guard C
//! evaluates C again, and the search ends only then. X is the end of the pair (A and its
//! partner) with the smaller |f| (A on a tie), Y the other end and Z = f(X); the f of C is
//! the one the firmware last stored for C in SOLVE's hidden registers, not a fresh
//! pulled-back one.
//!
//! **Error 8** (no root): X = B, Z = f(B), and Y is C when the patience ran out and the new
//! point when a parabola step failed.
//!
//! A number below 1E−99 is 0, so a next x that small is 0.
//!
//! The firmware has no limit on the number of calls (its longest logged run has 477). The
//! emulator stops a search after [`MAX_EVALUATIONS`] calls as a guard against a function
//! that never lets the search end; the firmware does not do that.

use super::wide::Wide;
use crate::invariant::Invariant;
use crate::number::Real;

/// The most calls of the function the emulator allows one search.
///
/// When the number of calls reaches it, the search ends with no root (Error 8), with X
/// the end with the smaller |f| of the newest point and its partner (in a `SameSide`
/// bracket the partner's f is the f the firmware last stored for C in SOLVE's hidden
/// registers). This is a guard of the emulator, not firmware behavior: no logged firmware
/// run needed more than 477, and the search ends by itself in every one of them.
pub const MAX_EVALUATIONS: u32 = 100_000;

/// What a finished search found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Solution {
    /// The root, or with no root the estimate the firmware keeps as B. A search that stops
    /// at [`MAX_EVALUATIONS`] has the newest point here when its |f| is smaller than the
    /// partner's.
    pub x: Real,
    /// The previous estimate: the other end of the final pair, the guard (or the last x)
    /// when there is no root, and `x` itself for an exact zero.
    pub previous: Real,
    /// The function value at `x`.
    pub f: Real,
    /// `true` if `x` is a root (see the module docs); `false` is Error 8.
    pub root: bool,
}

impl Solution {
    /// Returns the solution for an f that is zero at `x`.
    fn zero_at(x: Real) -> Solution {
        Solution {
            x,
            previous: x,
            f: Real::ZERO,
            root: true,
        }
    }

    /// Returns the root between two points that are a unit of the last digit apart: X is
    /// the end with the smaller |f|, `newest` on a tie.
    fn pair(newest: Point, other: Point) -> Solution {
        let (x, y) = if other.f.abs() < newest.f.abs() {
            (other, newest)
        } else {
            (newest, other)
        };
        Solution {
            x: x.x,
            previous: y.x,
            f: x.f,
            root: true,
        }
    }

    /// Returns the end the emulator imposes at [`MAX_EVALUATIONS`]: no root, X the point
    /// with the smaller |f| (`other` on a tie) and Y the other.
    fn abandoned(newest: Point, other: Point) -> Solution {
        if newest.f.abs() < other.f.abs() {
            Solution::no_root(newest, other.x)
        } else {
            Solution::no_root(other, newest.x)
        }
    }

    /// Returns the solution with no root: `best` in X and its f in Z, `previous` in Y.
    fn no_root(best: Point, previous: Real) -> Solution {
        Solution {
            x: best.x,
            previous,
            f: best.f,
            root: false,
        }
    }
}

/// What to do after giving the solver a function value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Evaluate the function at this x and feed the result.
    Evaluate(Real),
    /// The search is over.
    Done(Solution),
}

/// A sample of the function, or a stored stand-in for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Point {
    x: Real,
    /// f(x), except for a guard C kept through a pulled-back step, where it is the stored
    /// f the step used.
    f: Real,
}

/// How many more steps that do not improve on the best point the search puts up with
/// before a sign change. Only 0 to 3 exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Patience {
    Zero,
    One,
    Two,
    Three,
}

impl Patience {
    /// Returns one more step of patience, up to 3.
    fn gained(self) -> Patience {
        match self {
            Patience::Zero => Patience::One,
            Patience::One => Patience::Two,
            Patience::Two | Patience::Three => Patience::Three,
        }
    }

    /// Returns one less step of patience, or `None` if there was none left: the search
    /// gives up.
    fn lost(self) -> Option<Patience> {
        match self {
            Patience::Zero => None,
            Patience::One => Some(Patience::Zero),
            Patience::Two => Some(Patience::One),
            Patience::Three => Some(Patience::Two),
        }
    }
}

/// The search while every f so far has the same sign and none is zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Seeking {
    /// The newest point.
    a: Point,
    /// The point with the smallest |f| among the older ones (the older of the first two).
    b: Point,
    /// The next best older point; `None` after the second call and after a parabola step.
    guard: Option<Point>,
    patience: Patience,
}

/// The next move of a [`Seeking`] search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    /// Evaluate at the x of a secant step or flat jump.
    Secant(Real),
    /// Evaluate at the x of a parabola vertex or midpoint.
    Vertex(Real),
    /// The parabola step has no new x: Error 8.
    Stuck,
}

impl Plan {
    /// Returns the x of the step, if there is one.
    fn at(self) -> Option<Real> {
        match self {
            Plan::Secant(x) | Plan::Vertex(x) => Some(x),
            Plan::Stuck => None,
        }
    }
}

impl Seeking {
    fn plan(&self) -> Plan {
        match self.guard {
            Some(c) if self.b.f.abs() <= self.a.f.abs() => match vertex(self.a, self.b, c) {
                Some(x) => Plan::Vertex(x),
                None => Plan::Stuck,
            },
            _ => Plan::Secant(secant(self.a, self.b)),
        }
    }

    /// Returns the state after the function value `f` at the x of [`Seeking::plan`].
    fn feed(self, f: Real) -> Phase {
        let plan = self.plan();
        let n = Point {
            x: plan.at().unwrap_or(self.a.x),
            f,
        };
        let (best, second) = best_two(self.b, self.a, self.guard);
        if !same_side(n.f, self.a.f) {
            return Bracket::first(n, best);
        }
        let patience = match plan {
            Plan::Secant(_) => {
                let record = self.a.f.abs().min(self.b.f.abs());
                if n.f.abs() < record {
                    Some(self.patience.gained())
                } else {
                    self.patience.lost()
                }
            }
            Plan::Vertex(_) | Plan::Stuck => Some(self.patience),
        };
        let Some(patience) = patience else {
            return Phase::Finished(Solution::no_root(best, second.x));
        };
        let next = Seeking {
            a: n,
            b: best,
            guard: match plan {
                Plan::Vertex(_) => None,
                Plan::Secant(_) | Plan::Stuck => Some(second),
            },
            patience,
        };
        if next.plan() == Plan::Stuck {
            Phase::Finished(Solution::no_root(best, n.x))
        } else {
            Phase::Seeking(next)
        }
    }
}

/// The search once f has changed sign (or is 0 at a point that ends it).
///
/// A is the newest point and f(A) is not 0. The variant says which point is A's partner of
/// opposite sign, so the step never has to ask. The state always has a next x: a bracket
/// whose step finds none is a finished search (see [`Bracket::into_phase`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Bracket {
    /// B has the sign opposite to A's (or is 0) and is the partner.
    Opposite { a: Point, b: Point },
    /// A and B have the same sign. The partner is the older point C, whose f is the one
    /// the hidden registers hold: its f when it was last evaluated, or the stored f′ of the step
    /// that left it the guard.
    SameSide { a: Point, b: Point, c: Point },
}

/// The step of a [`Bracket`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Move {
    /// The x of the next call, or `None` when the step finds no new point.
    x: Option<Real>,
    /// The partner with the stored f the step used for it.
    partner: Point,
    /// The step landed on B and was moved back towards A: B stays B and the old A
    /// becomes the guard.
    swap: bool,
}

impl Bracket {
    /// Creates the bracket with A at the new point `a`, the older `b`, and `c` the point
    /// that the previous A and B leave on the other side.
    ///
    /// The variant follows the signs.
    fn new(a: Point, b: Point, c: Point) -> Bracket {
        if same_side(a.f, b.f) {
            Bracket::SameSide { a, b, c }
        } else {
            Bracket::Opposite { a, b }
        }
    }

    /// Returns the state at the call whose f first has another sign than A's (or is 0).
    ///
    /// `n` is that point and `best` the B that was kept.
    fn first(n: Point, best: Point) -> Phase {
        if n.f.is_zero() {
            Phase::Finished(Solution::zero_at(n.x))
        } else {
            Bracket::Opposite { a: n, b: best }.into_phase()
        }
    }

    /// Returns the search in this state: a bracket, or finished when the step finds no
    /// new x, with the pair of A and its partner.
    fn into_phase(self) -> Phase {
        if self.step().x.is_some() {
            Phase::Bracketed(self)
        } else {
            Phase::Finished(Solution::pair(self.a(), self.partner()))
        }
    }

    fn a(&self) -> Point {
        match *self {
            Bracket::Opposite { a, .. } | Bracket::SameSide { a, .. } => a,
        }
    }

    /// Returns the partner of A as the state holds it.
    fn partner(&self) -> Point {
        match *self {
            Bracket::Opposite { b, .. } => b,
            Bracket::SameSide { c, .. } => c,
        }
    }

    /// Returns the next step: where to evaluate, and the partner with the stored f it
    /// used.
    fn step(&self) -> Move {
        let (a, partner, f_used) = match *self {
            Bracket::Opposite { a, b } => (a, b, Wide::from(b.f)),
            Bracket::SameSide { a, b, c } => {
                let f = pulled_back_f(a, b, c.x);
                (
                    a,
                    Point {
                        x: c.x,
                        f: f.to_real().value,
                    },
                    f,
                )
            }
        };
        let w = Wide::from(partner.x).sub13(Wide::from(a.x));
        // f′/f(A) is not positive here, so the divisor is at least 1.
        let ratio = f_used.div13(Wide::from(a.f)).or_invariant(Wide::ZERO);
        let divisor = Wide::ONE.sub13(ratio).add13(BIAS);
        let step = w.div13(divisor).or_invariant(Wide::ZERO).round10();
        let raw = Wide::from(a.x).add13(step).to_real().value;
        let (x, swap) = if raw == a.x {
            let x = nudge(a.x, w.is_negative());
            ((x != partner.x).then_some(x), false)
        } else if raw == partner.x && matches!(self, Bracket::Opposite { .. }) {
            let x = nudge(partner.x, !w.is_negative());
            ((x != a.x).then_some(x), true)
        } else {
            (Some(raw), false)
        };
        Move { x, partner, swap }
    }

    /// Returns the state after the function value `f` at the x of [`Bracket::step`].
    ///
    /// The firmware sets the registers before it evaluates the new point, so f takes part
    /// only in the end test.
    fn feed(self, f: Real) -> Phase {
        let a = self.a();
        let step = self.step();
        let n = Point {
            x: step.x.unwrap_or(a.x),
            f,
        };
        if n.f.is_zero() {
            return Phase::Finished(Solution::zero_at(n.x));
        }
        if step.swap {
            Bracket::new(n, step.partner, a)
        } else {
            Bracket::new(n, a, step.partner)
        }
        .into_phase()
    }
}

/// Where a [`Solver`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Phase {
    /// The first estimate `at` is being evaluated; `then` follows.
    First { at: Real, then: Real },
    /// The second estimate `at` is being evaluated.
    Second { first: Point, at: Real },
    /// Every f so far has one sign.
    Seeking(Seeking),
    /// f has changed sign.
    Bracketed(Bracket),
    /// The search is over.
    Finished(Solution),
}

impl Phase {
    /// Returns the state after the function value `f` at [`Phase::pending`].
    fn feed(self, f: Real) -> Phase {
        match self {
            Phase::First { at, then } => {
                let first = Point { x: at, f };
                if f.is_zero() {
                    Phase::Finished(Solution::zero_at(at))
                } else {
                    Phase::Second { first, at: then }
                }
            }
            Phase::Second { first, at } => {
                let n = Point { x: at, f };
                if same_side(f, first.f) {
                    Phase::Seeking(Seeking {
                        a: n,
                        b: first,
                        guard: None,
                        patience: Patience::Three,
                    })
                } else {
                    Bracket::first(n, first)
                }
            }
            Phase::Seeking(s) => s.feed(f),
            Phase::Bracketed(b) => b.feed(f),
            Phase::Finished(_) => self,
        }
    }

    /// Returns the x to evaluate next (the solution's x once finished).
    fn pending(&self) -> Real {
        match self {
            Phase::First { at, .. } | Phase::Second { at, .. } => *at,
            Phase::Seeking(s) => s.plan().at().unwrap_or(s.a.x),
            Phase::Bracketed(b) => b.step().x.unwrap_or(b.a().x),
            Phase::Finished(solution) => solution.x,
        }
    }
}

/// The root search: feed it function values, and it says where to look next.
///
/// With the `serde` feature, deserializing fails on a state that cannot occur: the wrong
/// number of calls for the phase, more than [`MAX_EVALUATIONS`], an f of 0 or of
/// different signs where the search keeps only one sign, a bracket whose variant
/// disagrees with the signs of its f, a `SameSide` guard whose stored f has the sign of
/// A's, or a search (before or after the sign change) whose next step has no x.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "SolverRepr"))]
pub struct Solver {
    evaluations: u32,
    phase: Phase,
}

/// The shape of [`Solver`] before its state is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct SolverRepr {
    evaluations: u32,
    phase: Phase,
}

#[cfg(feature = "serde")]
impl TryFrom<SolverRepr> for Solver {
    type Error = String;

    fn try_from(v: SolverRepr) -> Result<Self, String> {
        let nonzero = |p: Point| !p.f.is_zero();
        let calls_ok = match v.phase {
            Phase::First { .. } => v.evaluations == 0,
            Phase::Second { first, .. } => v.evaluations == 1 && nonzero(first),
            Phase::Seeking(s) => {
                v.evaluations >= 2
                    && same_side(s.b.f, s.a.f)
                    && s.guard.is_none_or(|c| same_side(c.f, s.a.f))
                    && Seeking::plan(&s) != Plan::Stuck
            }
            Phase::Bracketed(b) => {
                let (a, b_point, same) = match b {
                    Bracket::Opposite { a, b } => (a, b, false),
                    Bracket::SameSide { a, b, .. } => (a, b, true),
                };
                v.evaluations >= 2
                    && nonzero(a)
                    && same_side(a.f, b_point.f) == same
                    && match b {
                        Bracket::SameSide { c, .. } => !same_side(c.f, a.f),
                        Bracket::Opposite { .. } => true,
                    }
                    && b.step().x.is_some()
            }
            Phase::Finished(_) => v.evaluations >= 1,
        };
        if !calls_ok {
            return Err("the number of calls or the points do not fit the search".to_string());
        }
        if v.evaluations > MAX_EVALUATIONS {
            return Err(format!(
                "{} evaluations, at most {MAX_EVALUATIONS}",
                v.evaluations
            ));
        }
        Ok(Solver {
            evaluations: v.evaluations,
            phase: v.phase,
        })
    }
}

impl Solver {
    /// Starts a search that evaluates `first`, then `second`.
    ///
    /// If the two are equal, the first call is at the estimate moved by one unit in its
    /// 7th significant digit away from zero (1E−7 if it is zero), and the second at the
    /// estimate itself (Owner's Handbook p. 192): from 5 the calls are 5.000001, then 5,
    /// and from −5 they are −5.000001, then −5 (hardware checks 29 and 29c).
    pub fn new(first: Real, second: Real) -> Solver {
        let at = if first == second {
            moved_estimate(first)
        } else {
            first
        };
        Solver {
            evaluations: 0,
            phase: Phase::First { at, then: second },
        }
    }

    /// Returns the x at which the function is to be evaluated next.
    pub fn pending(&self) -> Real {
        self.phase.pending()
    }

    /// Returns how many function values the solver has taken.
    #[cfg(test)]
    pub fn evaluations(&self) -> u32 {
        self.evaluations
    }

    /// Takes f at [`Solver::pending`] and returns the next x to evaluate or the result.
    ///
    /// After [`Step::Done`], further calls return the same result.
    pub fn feed(&mut self, f: Real) -> Step {
        if let Phase::Finished(solution) = self.phase {
            return Step::Done(solution);
        }
        self.evaluations = self.evaluations.saturating_add(1);
        let mut next = self.phase.feed(f);
        if self.evaluations >= MAX_EVALUATIONS {
            let pair = match next {
                Phase::Seeking(s) => Some((s.a, s.b)),
                Phase::Bracketed(b) => Some((b.a(), b.partner())),
                _ => None,
            };
            if let Some((newest, other)) = pair {
                next = Phase::Finished(Solution::abandoned(newest, other));
            }
        }
        self.phase = next;
        match next {
            Phase::Finished(solution) => Step::Done(solution),
            _ => Step::Evaluate(next.pending()),
        }
    }
}

// ---------------------------------------------------------------------------------------
// The firmware's steps. Stored values are `Real`, intermediate 13-digit ones `Wide`.
// The x and f the calculator stores are 10 digits, 0 below 1E−99 and clamped at
// 9.999999999E99 (`Wide::to_real`). The other 10-digit results of a step, such as a
// quotient, a ratio or a step, are rounded with `Wide::round10` and keep any exponent.
// ---------------------------------------------------------------------------------------

/// Added to the divisor of a step of the bracketed phase, 1E−9.
const BIAS: Wide = Wide::literal(1, -9);

/// The factor on the dividend of a secant step before a sign change, 1.000000001.
const GAIN: Wide = Wide::literal(1_000_000_001, -9);

/// The weight of the bias in the factor 1 + 1E−9 w when a step moves towards zero.
const TOWARDS_ZERO: Wide = Wide::literal(-1, -1);

/// The quotient of a flat jump, −100.
const FLAT_JUMP: Wide = Wide::literal(-100, 0);

/// |1 − f(o)/f(m)| at or below which a secant step is a flat jump, 0.01.
const FLAT: Wide = Wide::literal(1, -2);

/// Sets the step a pulled-back secant takes when the line misses the guard, 0.001.
const FLOOR: Wide = Wide::literal(1, -3);

/// The least r of a pulled-back step: its step is then w/1001.
const RATIO_MIN: Wide = Wide::literal(-1000, 0);

/// Half, the weight of the vertex step.
const HALF: Wide = Wide::literal(5, -1);

/// Returns `true` if both f are nonzero and have the same sign.
fn same_side(f: Real, g: Real) -> bool {
    !f.is_zero() && !g.is_zero() && f.is_negative() == g.is_negative()
}

/// Returns the 10-digit number next to `x`, one unit of its last digit up or down (1E−99
/// from 0).
///
/// Towards zero from a power of ten the unit is the one of the smaller numbers: below 10
/// comes 9.999999999, not 9.99999999.
fn nudge(x: Real, down: bool) -> Real {
    let unit = if x.is_zero() {
        Wide::literal(1, -99)
    } else if x.mantissa() == 1_000_000_000 && x.is_negative() != down {
        Wide::from_parts(false, 1, Wide::from(x).leading_exp() - 10)
    } else {
        Wide::from(x).unit_in_last_place()
    };
    Wide::from(x)
        .plus_exact(if down { unit.negated() } else { unit })
        .to_real()
        .value
}

/// Returns the two points with the smallest |f| out of `older`, `newer` and `guard`, in
/// that order; a tie keeps the earlier one.
fn best_two(older: Point, newer: Point, guard: Option<Point>) -> (Point, Point) {
    let (mut points, len) = match guard {
        Some(c) => ([older, newer, c], 3),
        None => ([older, newer, newer], 2),
    };
    let candidates = &mut points[..len];
    candidates.sort_by_key(|p| p.f.abs());
    match candidates {
        [first, second, ..] => (*first, *second),
        _ => (older, newer),
    }
}

/// Returns the next x of a search that has seen no sign change, from the two points `a`
/// and `b`: a secant step from the point m with the smaller |f| (`b` on a tie) towards
/// the other, o.
fn secant(a: Point, b: Point) -> Real {
    let (m, o) = if a.f.abs() < b.f.abs() {
        (a, b)
    } else {
        (b, a)
    };
    let distance = Wide::from(o.x).sub13(Wide::from(m.x));
    let flat = Wide::from(o.f)
        .div13(Wide::from(m.f))
        .is_none_or(|ratio| Wide::ONE.sub13(ratio).abs() <= FLAT);
    let quotient = if flat {
        FLAT_JUMP
    } else {
        let dividend = Wide::from(m.f).mul13(GAIN);
        dividend
            .div13(Wide::from(m.f).sub13(Wide::from(o.f)))
            .map_or(FLAT_JUMP, Wide::round10)
    };
    let step = distance.mul13(quotient);
    let x13 = Wide::from(m.x).add13(step);
    let away = !step.is_zero() && !x13.is_zero() && step.is_negative() == x13.is_negative();
    let weight = if away { Wide::ONE } else { TOWARDS_ZERO };
    let factor = Wide::ONE.add13(BIAS.mul13(weight));
    let x = x13.mul13(factor).to_real().value;
    if x == m.x {
        Wide::from(m.x).sub13(distance).to_real().value
    } else {
        x
    }
}

/// Returns the next x of a search with a guard `c` when `b` has the smallest |f|: the
/// vertex of the parabola through `a`, `b` and `c`, or the midpoint of `a` and `b` when
/// the parabola is degenerate or its vertex is `a` or `b`.
///
/// Returns `None` when the midpoint is `a` or `b`.
fn vertex(a: Point, b: Point, c: Point) -> Option<Real> {
    if let Some(x) = parabola_vertex(a, b, c)
        && x != b.x
        && x != a.x
    {
        return Some(x);
    }
    let midpoint = Wide::from(a.x)
        .add13(Wide::from(b.x))
        .div13(Wide::literal(2, 0))?
        .to_real()
        .value;
    (midpoint != a.x && midpoint != b.x).then_some(midpoint)
}

/// Returns the vertex of the parabola through three points, in 13-digit arithmetic with
/// only x rounded; `None` for a degenerate parabola (no curvature, or coinciding x).
fn parabola_vertex(a: Point, b: Point, c: Point) -> Option<Real> {
    let p = Wide::from(a.x).sub13(Wide::from(b.x));
    let q = Wide::from(c.x).sub13(Wide::from(b.x));
    let s1 = Wide::from(a.f).sub13(Wide::from(b.f)).div13(p)?;
    let s2 = Wide::from(c.f).sub13(Wide::from(b.f)).div13(q)?;
    // The curvature takes C − A from the points; p and q are cut to 13 digits.
    let k = s2.sub13(s1).div13(Wide::from(c.x).sub13(Wide::from(a.x)))?;
    if k.is_zero() {
        return None;
    }
    let g = s1.div13(k)?;
    Some(
        Wide::from(b.x)
            .add13(p.sub13(g).mul13(HALF))
            .to_real()
            .value,
    )
}

/// Returns the stored f′ of the guard at `c` that a bracketed step uses as the f of its
/// partner when A and B lie on one side: r′ f(A) for the ratio r′ of the module docs.
fn pulled_back_f(a: Point, b: Point, c: Real) -> Wide {
    let r = line_at(a, b, c);
    let r = if r.is_negative() && r.abs() < FLOOR {
        r.negated()
    } else {
        r
    };
    let ratio = if !r.is_negative() {
        let up = r.add13(FLOOR);
        let down = Wide::ONE.add13(r);
        up.div13(down).map_or(Wide::ZERO, Wide::negated)
    } else if r < RATIO_MIN {
        RATIO_MIN
    } else {
        r
    };
    ratio.mul13(Wide::from(a.f)).round10()
}

/// Returns the value at `c` of the line through A and B, divided by f(A), as r = 1 + q u
/// of the module docs.
///
/// The result is 1 when the line is flat or A and B coincide.
fn line_at(a: Point, b: Point, c: Real) -> Wide {
    if a.f == b.f {
        return Wide::ONE;
    }
    let (Some(ratio), Some(q)) = (
        Wide::from(b.f).div13(Wide::from(a.f)),
        Wide::from(c)
            .sub13(Wide::from(a.x))
            .div13(Wide::from(a.x).sub13(Wide::from(b.x))),
    ) else {
        return Wide::ONE;
    };
    let u = Wide::ONE.sub13(ratio);
    Wide::ONE.add13(q.mul13(u).round10()).round10()
}

/// Returns the estimate that replaces a single estimate in the first call: one unit in
/// the 7th significant digit further from zero, or 1E−7 for zero (p. 192).
fn moved_estimate(x: Real) -> Real {
    if x.is_zero() {
        return Real::from_scaled(1, -7);
    }
    let unit = Real::from_scaled(1, i32::from(x.exponent()) - 6);
    let moved = if x.is_negative() {
        x.minus(unit).value
    } else {
        x.plus(unit).value
    };
    if moved == x {
        // At the largest number the step goes the other way.
        if x.is_negative() {
            x.plus(unit).value
        } else {
            x.minus(unit).value
        }
    } else {
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number written like `-99.0000001` or `1.505960796E-25`.
    fn r(text: &str) -> Real {
        text.parse().unwrap()
    }

    fn pt(x: &str, f: &str) -> Point {
        Point { x: r(x), f: r(f) }
    }

    /// A guard at `x` whose f the step under test does not read.
    fn at(x: &str) -> Point {
        Point {
            x: r(x),
            f: Real::ZERO,
        }
    }

    /// The x² − 4 of check 72, exactly.
    fn square_minus_4(x: Real) -> Real {
        x.times(x).value.minus(r("4")).value
    }

    /// Feeds `f` to a solver from `first` and `second` until it ends. Returns the x of every
    /// call and the solution.
    fn solve(f: impl Fn(Real) -> Real, first: &str, second: &str) -> (Vec<Real>, Solution) {
        let mut solver = Solver::new(r(first), r(second));
        let mut xs = Vec::new();
        loop {
            let x = solver.pending();
            xs.push(x);
            if let Step::Done(solution) = solver.feed(f(x)) {
                return (xs, solution);
            }
        }
    }

    #[test]
    fn patience_goes_from_3_to_0_and_back_up_to_3_and_no_further() {
        let mut p = Patience::Three;
        for left in [Patience::Two, Patience::One, Patience::Zero] {
            p = p.lost().unwrap();
            assert_eq!(p, left);
        }
        assert_eq!(p.lost(), None);
        for more in [
            Patience::One,
            Patience::Two,
            Patience::Three,
            Patience::Three,
        ] {
            p = p.gained();
            assert_eq!(p, more);
        }
    }

    #[test]
    fn a_flat_start_jumps_100_times_the_distance_away() {
        // Check 73, f = 1 from 1 and 2: 1 - 100 (2 - 1) (1 + 1E-9), call 3.
        assert_eq!(secant(pt("2", "1"), pt("1", "1")), r("-99.0000001"));
        // And when f is nearly equal (call 5 of the same run: the points -99.0000001, 1 have
        // f = 1 as well).
        assert_eq!(
            secant(pt("-49.00000005", "1"), pt("1", "1")),
            r("5001.00001")
        );
    }

    #[test]
    fn a_secant_is_flat_up_to_a_change_of_exactly_1_percent() {
        // The firmware's third call, from f(1001) = f and f(1000) = 1.
        let cases = [
            ("1.009999999", "899.9999999"),
            ("1.01", "899.9999999"),
            ("1.010000001", "900.0000098"),
            ("1.0101", "900.9900988"),
        ];
        for (f, next) in cases {
            assert_eq!(secant(pt("1000", "1"), pt("1001", f)), r(next), "f = {f}");
        }
    }

    #[test]
    fn a_ratio_closer_to_zero_than_0_001_counts_as_positive() {
        // The firmware's fourth call, when the first three (1000, 2000 and 1500) return f, -f
        // and -1. The third x is the midpoint, so the ratio r is 2 - f.
        let cases = [
            ("2.001", "1000.499501"),
            ("2.000999999", "1000.997009"),
            ("2.0005", "1000.748504"),
            ("1.999", "1000.99701"),
        ];
        for (f, next) in cases {
            let mut solver = Solver::new(r("1000"), r("2000"));
            solver.feed(r(f));
            assert_eq!(
                solver.feed(r(&format!("-{f}"))),
                Step::Evaluate(r("1500")),
                "f = {f}"
            );
            assert_eq!(solver.feed(r("-1")), Step::Evaluate(r(next)), "f = {f}");
        }
    }

    #[test]
    fn a_secant_step_starts_from_the_point_with_the_smaller_f() {
        // The sunrise polynomial of check 74 from 1000 and 1100 (call 3).
        let (a, b) = (pt("1100", "37674.8199"), pt("1000", "24190.8194"));
        assert_eq!(secant(a, b), r("820.5961247"));
    }

    #[test]
    fn a_step_that_does_not_move_reflects_the_other_point_about_m() {
        // e^x - 2 from 3 and 500, f(500) overflowed: the quotient is about 1E-98, so
        // m + (o - m) q rounds back to m = 3, and the reflection is 3 - (500 - 3).
        let (a, b) = (pt("500", "9.999999999E99"), pt("3", "18.08553692"));
        assert_eq!(secant(a, b), r("-494"));
    }

    #[test]
    fn a_parabola_step_takes_the_vertex_or_else_the_midpoint() {
        // Call 15 of the run `check74b` in `tests/solve_firmware.rs`: B is the minimum of |f| among three points.
        let (a, b, c) = (
            pt("-918.4097482", "46350.35363"),
            pt("263.3956982", "8.76455223"),
            pt("293.7328387", "8.98953973"),
        );
        assert_eq!(vertex(a, b, c), Some(r("278.4496643")));
        // Check 73 call 4: all f equal, the parabola has no curvature.
        let (a, b, c) = (pt("-99.0000001", "1"), pt("1", "1"), pt("2", "1"));
        assert_eq!(vertex(a, b, c), Some(r("-49.00000005")));
        // The midpoint of two neighbours is one of them.
        let (a, b, c) = (pt("1", "1"), pt("1.000000001", "1"), pt("2", "1"));
        assert_eq!(vertex(a, b, c), None);
    }

    #[test]
    fn a_step_that_has_no_new_x_gives_up_with_error_8_at_b() {
        // e^x - 2 from 1 and 200: the third call is at 0.9999999999 with the same f as at 1,
        // so the midpoint of A and B is A or B (logged: X 1, Y 0.9999999999, Z f(1)).
        let mut s = Solver::new(r("1"), r("200"));
        assert_eq!(s.feed(r("0.718281828")), Step::Evaluate(r("200")));
        assert_eq!(
            s.feed(r("7.225973768E86")),
            Step::Evaluate(r("0.9999999999"))
        );
        assert_eq!(
            s.feed(r("0.718281828")),
            Step::Done(Solution {
                x: r("1"),
                previous: r("0.9999999999"),
                f: r("0.718281828"),
                root: false,
            })
        );
    }

    #[test]
    fn a_constant_gives_up_after_9_calls() {
        let (xs, solution) = solve(|_| r("1"), "1", "2");
        let want = [
            "1",
            "2",
            "-99.0000001",
            "-49.00000005",
            "5001.00001",
            "2501.000005",
            "-249999.0007",
            "-124999.0004",
            "12500001.05",
        ];
        assert_eq!(xs, want.map(r));
        assert_eq!(
            solution,
            Solution {
                x: r("1"),
                previous: r("-124999.0004"),
                f: r("1"),
                root: false,
            }
        );
    }

    #[test]
    fn a_root_found_at_a_call_ends_with_x_in_x_and_y() {
        let zero = Solution::zero_at(r("2"));
        let (_, found) = solve(square_minus_4, "2", "3");
        assert_eq!(found, zero);
        let (xs, found) = solve(square_minus_4, "3", "2");
        assert_eq!((xs.len(), found), (2, zero));
    }

    #[test]
    fn check_72_goes_through_the_same_nine_calls() {
        let (xs, solution) = solve(square_minus_4, "1", "3");
        let want = [
            "1",
            "3",
            "1.750000001",
            "1.947368421",
            "2.003558719",
            "1.999952593",
            "1.999999958",
            "2.000003513",
            "2",
        ];
        assert_eq!(xs, want.map(r));
        assert_eq!(solution, Solution::zero_at(r("2")));
    }

    #[test]
    fn a_single_estimate_is_called_after_the_estimate_moved_by_1000_units() {
        assert_eq!(Solver::new(r("1"), r("1")).pending(), r("1.000001"));
        assert_eq!(
            Solver::new(r("-0.25"), r("-0.25")).pending(),
            r("-0.2500001")
        );
        assert_eq!(Solver::new(Real::ZERO, Real::ZERO).pending(), r("1E-7"));
        let (xs, _) = solve(|x| x.minus(r("3")).value, "100", "100");
        assert_eq!(xs[..2], [r("100.0001"), r("100")]);
    }

    #[test]
    fn a_secant_toward_the_opposite_point_of_a_bracket() {
        // Check 72 call 3: A = 3 (f 5), B = 1 (f -3).
        let bracket = Bracket::new(pt("3", "5"), pt("1", "-3"), at("3"));
        assert!(matches!(bracket, Bracket::Opposite { .. }));
        assert_eq!(bracket.step().x, Some(r("1.750000001")));
    }

    #[test]
    fn the_guard_is_pulled_back_by_the_ratio_of_the_line_through_a_and_b() {
        // (A, B, C, next x, stored f of C) from the firmware's registers.
        let cases = [
            // r between -1000 and -0.001: the plain secant (check 72 call 5).
            (
                "1.947368421",
                "-0.207756233",
                "1.750000001",
                "-0.937499996",
                "3",
                "2.003558719",
                "3.684210525",
            ),
            // r < -1000: the least step, w/1001 (check 72 call 8).
            (
                "1.999999958",
                "-1.68E-7",
                "1.999952593",
                "-0.000189626",
                "2.003558719",
                "2.000003513",
                "0.000168",
            ),
            // r >= 0: the line misses C (x² - 3x - 10, call 5).
            (
                "2.881355938",
                "-10.34185577",
                "1.428571436",
                "-12.24489796",
                "10",
                "9.409586486",
                "0.9353179691",
            ),
            // -0.001 < r < 0: treated like r > 0 (e^x - 2 from -3, single estimate).
            (
                "-1.989109164",
                "-1.863182747",
                "-1.98933366",
                "-1.863213459",
                "11.63587889",
                "11.61663635",
                "0.00263508862",
            ),
        ];
        for (ax, af, bx, bf, c, next, f) in cases {
            let (a, b) = (pt(ax, af), pt(bx, bf));
            assert_eq!(
                pulled_back_f(a, b, r(c)).round10(),
                Wide::from(r(f)),
                "f of C for {next}"
            );
            let bracket = Bracket::new(a, b, at(c));
            assert!(matches!(bracket, Bracket::SameSide { .. }));
            assert_eq!(
                bracket.step(),
                Move {
                    x: Some(r(next)),
                    partner: Point { x: r(c), f: r(f) },
                    swap: false
                }
            );
        }
    }

    #[test]
    fn a_step_that_lands_on_a_or_on_the_partner_moves_one_unit() {
        // A step of 9999999987.00000001 from 1E10 is cut to 10 digits first (x - 3, call 3).
        let far = Bracket::new(pt("1E10", "9999999997"), pt("1", "-2"), at("1E10"));
        assert_eq!(far.step().x, Some(r("13")));
        // The step is no step at all: one unit of the last digit towards B (e^x - 2 from 0
        // and 100, call 4).
        let a = Bracket::new(
            pt("1E-7", "-0.9999999"),
            pt("100", "2.688117142E43"),
            at("0"),
        );
        assert_eq!(a.step().x, Some(r("1.000000001E-7")));
        // The step lands on B (x² - 2, call 9): one unit back towards A.
        let b = Bracket::new(
            pt("1.414213982", "1.187E-6"),
            pt("1.414213562", "-1E-9"),
            at("0"),
        );
        let step = b.step();
        assert_eq!(step.x, Some(r("1.414213563")));
        assert!(step.swap);
    }

    #[test]
    fn a_new_point_next_to_the_old_b_ends_the_search_with_the_smaller_f_in_x() {
        let bracket = Bracket::new(
            pt("1.414213982", "1.187E-6"),
            pt("1.414213562", "-1E-9"),
            at("0"),
        );
        let Phase::Finished(solution) = bracket.feed(r("2E-9")) else {
            panic!("the search goes on");
        };
        assert_eq!(
            solution,
            Solution {
                x: r("1.414213562"),
                previous: r("1.414213563"),
                f: r("-1E-9"),
                root: true,
            }
        );
    }

    #[test]
    fn a_step_onto_b_swaps_b_and_the_guard() {
        // (x - 1)^5 from -4 and 6, call 5: the step lands on B at 1.000000002 and goes one
        // unit back to 1.000000001; B stays B and the old A becomes the guard.
        let bracket = Bracket::new(
            pt("0.995004997", "-3.109415556E-12"),
            pt("1.000000002", "3.2E-44"),
            at("-4"),
        );
        assert!(matches!(bracket, Bracket::Opposite { .. }));
        let next = bracket.feed(r("1E-45"));
        assert_eq!(
            next,
            Phase::Bracketed(Bracket::SameSide {
                a: pt("1.000000001", "1E-45"),
                b: pt("1.000000002", "3.2E-44"),
                c: pt("0.995004997", "-3.109415556E-12"),
            })
        );
    }

    #[test]
    fn a_nudge_moves_one_unit_of_the_last_digit() {
        assert_eq!(nudge(r("1.5"), true), r("1.499999999"));
        assert_eq!(nudge(r("-1.5"), false), r("-1.499999999"));
        assert_eq!(nudge(Real::ZERO, false), r("1E-99"));
        // Towards zero across a power of ten the neighbour has the smaller unit.
        assert_eq!(nudge(r("1"), true), r("0.9999999999"));
        assert_eq!(nudge(r("10"), true), r("9.999999999"));
        assert_eq!(nudge(r("-10"), false), r("-9.999999999"));
        assert_eq!(nudge(r("9.999999999"), false), r("10"));
        assert_eq!(nudge(r("10"), false), r("10.00000001"));
    }

    #[test]
    fn a_swap_happens_whatever_the_sign_of_the_new_f() {
        let bracket = Bracket::new(
            pt("1.414213982", "1.187E-6"),
            pt("1.414213562", "-1E-9"),
            at("0"),
        );
        // The step lands on B and goes back to 1.414213563. Its f has the sign of B, not
        // of A, yet B stays B and the old A becomes the guard.
        let Phase::Bracketed(next) = bracket.feed(r("-5E-10")) else {
            panic!("the search ends");
        };
        assert_eq!(
            next,
            Bracket::SameSide {
                a: pt("1.414213563", "-5E-10"),
                b: pt("1.414213562", "-1E-9"),
                c: pt("1.414213982", "1.187E-6"),
            }
        );
    }

    #[test]
    fn a_parabola_vertex_on_a_falls_back_to_the_midpoint() {
        // The parabola through (1, 1), (2, 0), (3, 1) has its vertex at A = 2.
        let (a, b, c) = (pt("2", "0"), pt("1", "1"), pt("3", "1"));
        assert_eq!(parabola_vertex(a, b, c), Some(r("2")));
        assert_eq!(vertex(a, b, c), Some(r("1.5")));
    }

    #[test]
    fn a_next_x_below_1e_99_is_zero() {
        // 1/x from -1 and 2 runs into the pole, where the next x underflows to 0 (the run
        // stops there: its function would fail).
        let mut solver = Solver::new(r("-1"), r("2"));
        let mut calls = 0;
        loop {
            let x = solver.pending();
            if x.is_zero() {
                break;
            }
            calls += 1;
            let f = Real::ONE.divided_by(x).unwrap().value;
            assert!(matches!(solver.feed(f), Step::Evaluate(_)), "call {calls}");
        }
        assert_eq!(calls, 447);
    }

    #[test]
    fn the_emulators_guard_ends_a_search_that_does_not_end() {
        let mut solver = Solver::new(r("1"), r("2"));
        solver.feed(r("1"));
        solver.feed(r("1"));
        solver.evaluations = MAX_EVALUATIONS - 1;
        // The least |f| is at B, the point of call 1 (x = 1, f = 1: a tie keeps B).
        assert_eq!(
            solver.feed(r("1")),
            Step::Done(Solution {
                x: r("1"),
                previous: r("-99.0000001"),
                f: r("1"),
                root: false,
            })
        );
        assert_eq!(solver.evaluations(), MAX_EVALUATIONS);
    }

    #[test]
    fn a_finished_solver_repeats_its_answer() {
        let mut solver = Solver::new(r("2"), r("3"));
        let done = solver.feed(Real::ZERO);
        assert_eq!(done, Step::Done(Solution::zero_at(r("2"))));
        assert_eq!(solver.feed(r("5")), done);
        assert_eq!(solver.evaluations(), 1);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_saved_solver_continues_exactly() {
        // A search through every phase: the two estimates, a secant with no guard, a guard
        // and a parabola (x² + 1 has no root), a bracket and its pulled-back steps.
        for (f, first, second) in [
            (square_minus_4 as fn(Real) -> Real, "1", "3"),
            (|x: Real| x.times(x).value.plus(r("1")).value, "1", "2"),
            (
                |x: Real| x.times(x).value.times(x).value.minus(r("2")).value,
                "1",
                "5",
            ),
        ] {
            let mut solver = Solver::new(r(first), r(second));
            for _ in 0..40 {
                let saved = serde_json::to_string(&solver).unwrap();
                let mut loaded: Solver = serde_json::from_str(&saved).unwrap();
                assert_eq!(loaded, solver, "{saved}");
                let step = solver.feed(f(solver.pending()));
                assert_eq!(loaded.feed(f(loaded.pending())), step);
                if matches!(step, Step::Done(_)) {
                    break;
                }
            }
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_solver_that_cannot_occur_does_not_load() {
        let load = |json: &str| serde_json::from_str::<Solver>(json);
        // Still looking for a sign change: f stays positive.
        let mut seeking = Solver::new(r("1"), r("2"));
        for _ in 0..3 {
            let x = seeking.pending();
            seeking.feed(x.times(x).value.plus(r("1")).value);
        }
        let json = serde_json::to_string(&seeking).unwrap();
        assert!(json.contains("Seeking"), "{json}");
        assert!(load(&json).is_ok());
        let tampered = [
            // The wrong number of calls for the phase, and too many for the guard.
            json.replacen("\"evaluations\":3", "\"evaluations\":1", 1),
            json.replacen("\"evaluations\":3", "\"evaluations\":100001", 1),
            // A patience that does not exist.
            json.replacen("\"patience\":\"Three\"", "\"patience\":\"Four\"", 1),
            json.replacen("\"patience\":\"Three\"", "\"patience\":3", 1),
            // A different sign of f at A.
            json.replacen("\"f\":{\"negative\":false", "\"f\":{\"negative\":true", 1),
        ];
        for t in tampered {
            assert_ne!(t, json);
            assert!(load(&t).is_err(), "{t}");
        }
        // Brackets built directly: each valid one loads, and the variants of it that cannot
        // occur do not.
        let bracket = |bracket| {
            serde_json::to_string(&Solver {
                evaluations: 5,
                phase: Phase::Bracketed(bracket),
            })
            .unwrap()
        };
        // A bracket with a next x loads.
        let valid = bracket(Bracket::Opposite {
            a: pt("1.414213562", "-1E-9"),
            b: pt("1.414213982", "2E-9"),
        });
        assert!(load(&valid).is_ok(), "{valid}");
        // The next step has no x: A and B are adjacent, and the step rounds onto them.
        let stuck = bracket(Bracket::Opposite {
            a: pt("1.414213562", "-1E-9"),
            b: pt("1.414213563", "2E-9"),
        });
        assert!(load(&stuck).is_err(), "{stuck}");
        // A SameSide bracket: A and B have one sign, and the guard C the other.
        let same_side = |b_f, c_f| {
            bracket(Bracket::SameSide {
                a: pt("3", "5"),
                b: pt("2", b_f),
                c: pt("1", c_f),
            })
        };
        let valid = same_side("3", "-1");
        assert!(load(&valid).is_ok(), "{valid}");
        // The variant disagrees with the signs of A and B.
        let wrong_variant = same_side("-3", "-1");
        assert!(load(&wrong_variant).is_err(), "{wrong_variant}");
        // The guard's stored f has the sign of A's.
        let wrong_guard = same_side("3", "1");
        assert!(load(&wrong_guard).is_err(), "{wrong_guard}");
        // A search that is not started has made no call.
        let fresh = serde_json::to_string(&Solver::new(r("1"), r("2"))).unwrap();
        assert!(load(&fresh).is_ok());
        assert!(load(&fresh.replacen("\"evaluations\":0", "\"evaluations\":4", 1)).is_err());
    }
}
