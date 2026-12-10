//! The root search behind SOLVE (`f ÷ label`), as a state machine that does not know
//! about the calculator.
//!
//! A [`Solver`] is given two estimates. It names the x at which the function must be
//! evaluated ([`Solver::pending`]), takes the function value ([`Solver::feed`]) and
//! returns the next x or the final [`Solution`]. The caller owns the function, so the
//! same machine runs a user's program on the calculator and a Rust closure in a test.
//!
//! The search follows what the Owner's Handbook describes in Section 13 and Appendix D
//! (pp. 220-223 and 226-230), not the HP-15C's own routine, so the path of estimates
//! differs from the real calculator's; the results it promises are the same:
//!
//! - **A root** is an x with f(x) = 0 exactly, or two 10-digit numbers that differ by one
//!   unit in the 10th digit and have function values of opposite sign (a sign change at a
//!   discontinuity or a pole counts). For a sign change the solution holds the one with
//!   the smaller |f| and the other as the previous estimate; for an exact zero the
//!   previous estimate is the root itself, as Kahan describes (HP Journal, December 1979,
//!   p. 21).
//! - **No root** ends the search with Error 8 at the estimate with the smallest |f|. It
//!   happens when f keeps one nonzero value over several samples, when |f| has a nonzero
//!   minimum that the search has pinned down, and, as a last resort, after
//!   [`MAX_EVALUATIONS`] evaluations.
//!
//! The search has three stages:
//!
//! 1. **No sign change yet.** Secant steps through the two points with the smallest |f|.
//!    When several steps in a row go the same way and |f| shrinks slowly (an asymptote, a
//!    root of high multiplicity), the step doubles each time. A flat function takes
//!    steps 16 times the last one. Once a third point has a larger |f| than the one
//!    between it and a neighbor, the minimum of |f| is bracketed and a parabola fit
//!    narrows it, with a bisection every other step if the interval does not shrink.
//! 2. **A sign change.** The interval between the two estimates shrinks with Illinois
//!    regula falsi, and with a bisection (geometric when the ends are far apart in size)
//!    whenever two steps in a row have not halved the interval, until the ends are
//!    adjacent 10-digit numbers.
//! 3. **The end.** [`Step::Done`].
//!
//! Internal arithmetic is `f64`; every x handed out is a [`Real`], and no x is handed out
//! twice in a row.

use crate::number::Real;

/// The most evaluations of the function before a sign change is found. Beyond it the
/// search gives up with no root. Once the function has changed sign the search always
/// runs to adjacent numbers, however many evaluations that takes.
pub const MAX_EVALUATIONS: u16 = 500;

/// Consecutive samples with the same nonzero function value that end the search.
const FLAT_LIMIT: u8 = 6;

/// How much a step grows over the last one while the function is flat.
const FLAT_GROWTH: f64 = 16.0;

/// A step counts as slow when |f| shrinks to more than this fraction of the best |f|.
const SLOW_RATIO: f64 = 0.01;

/// The factor by which a step grows for each slow step in a row before it.
const ACCELERATION: f64 = 2.0;

/// The largest number of doublings of an accelerated step.
const MAX_STREAK: u8 = 60;

/// An interval of at most this fraction of |x| around the minimum of |f| is narrow
/// enough to stop.
const MINIMUM_WIDTH: f64 = 4e-6;

/// The |x| below which the minimum-width test uses this instead, so a minimum at or near
/// zero ends (to within 4E−12) rather than shrinking until f rounds flat.
const MINIMUM_FLOOR: f64 = 1e-6;

/// How much larger than |f| at the best point |f| may be at the walls of a minimum near
/// zero for the interval to count as flat, as a fraction.
const FLAT_BOTTOM: f64 = 1e-6;

/// |f| at the best point below this fraction of |f| at both walls selects the square-root
/// parabola.
const DEEP_MINIMUM: f64 = 1e-1;

/// A parabola vertex this close to the best x, as a fraction of |x|, is no new information.
const VERTEX_TOLERANCE: f64 = 1e-7;

/// Two steps in a row that have not halved the interval force a bisection.
const STALL_LIMIT: u8 = 2;

/// The smallest positive 10-digit magnitude.
const TINY: f64 = 1e-99;

/// A sample of the function: f(x).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Point {
    x: Real,
    f: Real,
}

/// What a finished search found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Solution {
    /// The root, or with no root the estimate with the smallest |f|.
    pub x: Real,
    /// The previous estimate: the other end of the final interval, the last x tried when
    /// there is no root, and `x` itself for an exact zero.
    pub previous: Real,
    /// The function value at `x`.
    pub f: Real,
    /// Whether `x` is a root (see the module docs). `false` is Error 8.
    pub root: bool,
}

/// What to do after giving the solver a function value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Evaluate the function at this x and feed the result.
    Evaluate(Real),
    /// The search is over.
    Done(Solution),
}

/// Which end of a bracket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Side {
    A,
    B,
}

/// An interval whose ends have function values of opposite sign.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Bracket {
    a: Point,
    b: Point,
    /// How many times the retained end's f has been halved (the Illinois rule).
    a_halvings: u8,
    b_halvings: u8,
    /// The end that was added last.
    newest: Side,
    /// The width of the interval when it last halved, and the steps since.
    reference_width: Real,
    stall: u8,
}

/// The search for a sign change.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Search {
    /// Every sample so far, in the order they were taken (at most [`MAX_EVALUATIONS`]
    /// before the search ends). All have the same sign of f.
    points: Vec<Point>,
    /// The sign of every f so far.
    negative: bool,
    /// Steps in a row that went the same way with |f| shrinking slowly.
    streak: u8,
    /// Samples in a row with the same f.
    flat: u8,
    /// The interval around the minimum when it last halved; zero when not yet set.
    reference_width: Real,
    stall: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Stage {
    /// The first estimate is being evaluated; `second` follows.
    First {
        second: Real,
    },
    /// The second estimate is being evaluated.
    Second {
        first: Point,
    },
    Search(Search),
    Bracket(Bracket),
    /// The search is over.
    Finished(Solution),
}

/// The root search: feed it function values, and it says where to look next.
///
/// With the `serde` feature, deserializing fails on a state that cannot occur: a bracket
/// whose ends do not have opposite signs, a search with the wrong number of points or
/// points of both signs, or more than [`MAX_EVALUATIONS`] evaluations without a sign
/// change (a bracket has no limit).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "SolverRepr"))]
pub struct Solver {
    evaluations: u16,
    pending: Real,
    stage: Stage,
}

/// The shape of [`Solver`] before its state is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct SolverRepr {
    evaluations: u16,
    pending: Real,
    stage: Stage,
}

#[cfg(feature = "serde")]
impl TryFrom<SolverRepr> for Solver {
    type Error = String;

    fn try_from(v: SolverRepr) -> Result<Self, String> {
        // A bracket runs to the end however long it takes; before one is found the cap
        // applies.
        if v.evaluations > MAX_EVALUATIONS && !matches!(v.stage, Stage::Bracket(_)) {
            return Err(format!(
                "{} evaluations without a sign change, at most {MAX_EVALUATIONS}",
                v.evaluations
            ));
        }
        match &v.stage {
            Stage::Bracket(b) => {
                let opposite = !b.a.f.is_zero()
                    && !b.b.f.is_zero()
                    && b.a.f.is_negative() != b.b.f.is_negative();
                if !opposite || b.a.x == b.b.x {
                    return Err("a bracket needs two distinct x with opposite f".to_string());
                }
            }
            Stage::Search(s) => {
                let signs_agree = s
                    .points
                    .iter()
                    .all(|p| !p.f.is_zero() && p.f.is_negative() == s.negative);
                if s.points.len() < 2
                    || s.points.len() > usize::from(MAX_EVALUATIONS)
                    || !signs_agree
                {
                    return Err(format!(
                        "a search needs 2 to {MAX_EVALUATIONS} points of one sign"
                    ));
                }
            }
            Stage::First { .. } | Stage::Second { .. } | Stage::Finished(_) => {}
        }
        Ok(Solver {
            evaluations: v.evaluations,
            pending: v.pending,
            stage: v.stage,
        })
    }
}

impl Solver {
    /// Starts a search that evaluates `first`, then `second`.
    ///
    /// If the two are equal, the first call is at the estimate moved by one unit in its
    /// 7th significant digit away from zero (1E−7 if it is zero), and the second at the
    /// estimate itself (Owner's Handbook p. 192): from 5 the calls are 5.000001, then 5,
    /// and from −5 they are −5.000001, then −5. Measured on an original HP-15C
    /// (2026-12-09).
    pub fn new(first: Real, second: Real) -> Solver {
        let (first, second) = if first == second {
            (moved_estimate(first), first)
        } else {
            (first, second)
        };
        Solver {
            evaluations: 0,
            pending: first,
            stage: Stage::First { second },
        }
    }

    /// The x at which the function is to be evaluated next.
    pub fn pending(&self) -> Real {
        self.pending
    }

    /// How many function values the solver has taken.
    #[cfg(test)]
    pub fn evaluations(&self) -> u16 {
        self.evaluations
    }

    /// Takes f at [`Solver::pending`] and returns the next x to evaluate or the result.
    ///
    /// After [`Step::Done`], further calls return the same result.
    pub fn feed(&mut self, f: Real) -> Step {
        if let Stage::Finished(solution) = self.stage {
            return Step::Done(solution);
        }
        self.evaluations = self.evaluations.saturating_add(1);
        let point = Point { x: self.pending, f };
        // The stage moves out of `self` (a search holds every sample) and the new one is
        // stored below.
        let stage = std::mem::replace(&mut self.stage, Stage::First { second: point.x });
        let (stage, step) = advance(stage, point, self.evaluations);
        // The cap on evaluations is applied in `search_next`: once there is a sign change
        // the search always runs to adjacent numbers.
        let (stage, step) = match step {
            Step::Evaluate(_) => (stage, step),
            Step::Done(solution) => (Stage::Finished(solution), step),
        };
        if let Step::Evaluate(x) = step {
            self.pending = x;
        }
        self.stage = stage;
        step
    }
}

/// The estimate that replaces a single estimate in the first call: one unit in the 7th
/// significant digit further from zero, or 1E−7 for zero (p. 192).
fn moved_estimate(x: Real) -> Real {
    if x.is_zero() {
        return Real::from_scaled(false, 1, -7);
    }
    let unit = Real::from_scaled(false, 1, i32::from(x.exponent()) - 6);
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

fn val(r: Real) -> f64 {
    r.to_f64()
}

/// The 10-digit number nearest `x`, or `None` for NaN. Beyond the range it clamps.
fn real(x: f64) -> Option<Real> {
    Real::from_f64(x).ok().map(|a| a.value)
}

fn solution(x: Real, previous: Real, f: Real, root: bool) -> Solution {
    Solution {
        x,
        previous,
        f,
        root,
    }
}

/// Takes one function value in `stage`, which is not [`Stage::Finished`].
fn advance(stage: Stage, p: Point, count: u16) -> (Stage, Step) {
    match stage {
        Stage::First { second } => {
            if p.f.is_zero() {
                return finish(solution(p.x, p.x, p.f, true));
            }
            (Stage::Second { first: p }, Step::Evaluate(second))
        }
        Stage::Second { first } => {
            if p.f.is_zero() {
                return finish(solution(p.x, p.x, p.f, true));
            }
            if p.f.is_negative() != first.f.is_negative() {
                return bracket_next(new_bracket(first, p));
            }
            let search = Search {
                points: vec![first, p],
                negative: p.f.is_negative(),
                streak: 0,
                flat: u8::from(first.f == p.f),
                reference_width: Real::ZERO,
                stall: 0,
            };
            search_next(search, count)
        }
        Stage::Search(s) => search_step(s, p, count),
        Stage::Bracket(b) => bracket_step(b, p),
        Stage::Finished(s) => finish(s),
    }
}

fn finish(s: Solution) -> (Stage, Step) {
    (Stage::Finished(s), Step::Done(s))
}

/// The two points ordered by |f|, the smaller first; the first of a tie comes first.
fn better_first(a: Point, b: Point) -> (Point, Point) {
    if b.f.abs() < a.f.abs() {
        (b, a)
    } else {
        (a, b)
    }
}

// ---------------------------------------------------------------------------------
// Stage 2: a sign change.
// ---------------------------------------------------------------------------------

/// A bracket from an older sample and a newer one of opposite sign.
fn new_bracket(older: Point, newer: Point) -> Bracket {
    Bracket {
        a: older,
        b: newer,
        a_halvings: 0,
        b_halvings: 0,
        newest: Side::B,
        reference_width: newer.x.minus(older.x).value.abs(),
        stall: 0,
    }
}

fn bracket_step(mut br: Bracket, p: Point) -> (Stage, Step) {
    if p.f.is_zero() {
        return finish(solution(p.x, p.x, p.f, true));
    }
    let side = if p.f.is_negative() == br.a.f.is_negative() {
        Side::A
    } else {
        Side::B
    };
    // Illinois: when the same end is replaced twice in a row, the retained end's f
    // counts half as much, which stops it from pinning one end of the interval.
    let repeated = side == br.newest;
    match side {
        Side::A => {
            br.a = p;
            br.a_halvings = 0;
            if repeated {
                br.b_halvings = br.b_halvings.saturating_add(1).min(MAX_STREAK);
            }
        }
        Side::B => {
            br.b = p;
            br.b_halvings = 0;
            if repeated {
                br.a_halvings = br.a_halvings.saturating_add(1).min(MAX_STREAK);
            }
        }
    }
    br.newest = side;
    let width = br.b.x.minus(br.a.x).value.abs();
    if val(width) <= val(br.reference_width) / 2.0 {
        br.reference_width = width;
        br.stall = 0;
    } else {
        br.stall = br.stall.saturating_add(1);
    }
    bracket_next(br)
}

/// The next x inside the bracket, or the root when the ends are adjacent numbers.
fn bracket_next(br: Bracket) -> (Stage, Step) {
    let (lo, hi) = if br.a.x < br.b.x {
        (br.a.x, br.b.x)
    } else {
        (br.b.x, br.a.x)
    };
    if lo.next_up().is_none_or(|next| next >= hi) {
        let (best, other) = better_first(
            if br.newest == Side::A { br.a } else { br.b },
            if br.newest == Side::A { br.b } else { br.a },
        );
        return finish(solution(best.x, other.x, best.f, true));
    }
    let wanted = if br.stall >= STALL_LIMIT {
        bisection_point(lo, hi)
    } else {
        let scale = |p: Point, halvings: u8| val(p.f) * 0.5f64.powi(i32::from(halvings));
        let (xa, xb) = (val(br.a.x), val(br.b.x));
        let (fa, fb) = (scale(br.a, br.a_halvings), scale(br.b, br.b_halvings));
        let t = fa / (fa - fb);
        let x = xa + t * (xb - xa);
        if x.is_finite() {
            x
        } else {
            bisection_point(lo, hi)
        }
    };
    let x = inside(wanted, lo, hi);
    (Stage::Bracket(br), Step::Evaluate(x))
}

/// `wanted` rounded to a 10-digit number strictly between `lo` and `hi`, which are not
/// adjacent.
fn inside(wanted: f64, lo: Real, hi: Real) -> Real {
    let candidate = real(wanted);
    match candidate {
        Some(c) if c > lo && c < hi => c,
        Some(c) if c >= hi => hi.next_down().unwrap_or(lo),
        _ => lo.next_up().unwrap_or(hi),
    }
}

/// A point in the middle of `lo` and `hi`: the arithmetic mean, but the geometric mean
/// (of the magnitudes) when both are on one side of zero and differ by more than a factor
/// of 4, and 0 when they straddle it.
fn bisection_point(lo: Real, hi: Real) -> f64 {
    let (l, h) = (val(lo), val(hi));
    let (near, far, sign) = if l >= 0.0 {
        (l.max(TINY), h, 1.0)
    } else if h <= 0.0 {
        ((-h).max(TINY), -l, -1.0)
    } else {
        return 0.0;
    };
    let mean = if far > 4.0 * near {
        (near * far).sqrt()
    } else {
        near.midpoint(far)
    };
    sign * mean
}

// ---------------------------------------------------------------------------------
// Stage 1: no sign change yet.
// ---------------------------------------------------------------------------------

/// The smallest |f| among the samples.
fn lowest(points: &[Point]) -> Option<Real> {
    points.iter().map(|p| p.f.abs()).min()
}

/// The first sample with the smallest |f|.
fn first_best(points: &[Point]) -> Option<Point> {
    let low = lowest(points)?;
    points.iter().find(|p| p.f.abs() == low).copied()
}

fn no_root(s: &Search) -> Solution {
    let Some(best) = first_best(&s.points) else {
        return solution(Real::ZERO, Real::ZERO, Real::ZERO, false);
    };
    let previous = s
        .points
        .iter()
        .rev()
        .map(|p| p.x)
        .find(|&x| x != best.x)
        .unwrap_or(best.x);
    solution(best.x, previous, best.f, false)
}

fn direction(from: Real, to: Real) -> i8 {
    match to.cmp(&from) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

fn search_step(mut s: Search, p: Point, count: u16) -> (Stage, Step) {
    if p.f.is_zero() {
        return finish(solution(p.x, p.x, p.f, true));
    }
    let Some(&last) = s.points.last() else {
        return finish(no_root(&s));
    };
    if p.f.is_negative() != s.negative {
        return bracket_next(new_bracket(last, p));
    }
    let before_last = s
        .points
        .len()
        .checked_sub(2)
        .and_then(|i| s.points.get(i))
        .map_or(last.x, |q| q.x);
    let low = s
        .points
        .iter()
        .map(|p| p.f.abs())
        .fold(last.f.abs(), Ord::min);
    let improved = p.f.abs() < low;
    let same_way = direction(last.x, p.x) == direction(before_last, last.x);
    let slow = val(p.f.abs()) > SLOW_RATIO * val(low);
    s.streak = if improved && same_way && slow {
        s.streak.saturating_add(1).min(MAX_STREAK)
    } else {
        0
    };
    s.flat = if p.f == last.f {
        s.flat.saturating_add(1)
    } else {
        0
    };
    s.points.push(p);
    search_next(s, count)
}

/// The samples around the best one, as (left, middle, right) by x, if |f| has a minimum
/// between the outer two.
///
/// The samples with the lowest |f| (more than one when |f| is tied) form the middle
/// group, and the walls are the nearest samples on either side of the group with a
/// strictly larger |f|. Without a wall on both sides the minimum is not bracketed: a tie
/// of rounded values at the best point says nothing about where |f| goes next. The
/// fourth element of the result is the number of samples in the group.
fn bracketed_minimum(points: &[Point]) -> Option<(Point, Point, Point, usize)> {
    let low = lowest(points)?;
    let mut group: Vec<Point> = points
        .iter()
        .filter(|p| p.f.abs() == low)
        .copied()
        .collect();
    group.sort_by_key(|p| p.x);
    let (first, last) = (group.first()?.x, group.last()?.x);
    let wall = |q: &&Point| q.f.abs() > low;
    let left = points
        .iter()
        .filter(wall)
        .filter(|q| q.x < first)
        .max_by_key(|q| q.x)?;
    let right = points
        .iter()
        .filter(wall)
        .filter(|q| q.x > last)
        .min_by_key(|q| q.x)?;
    let middle = *group.get(group.len() / 2)?;
    Some((*left, middle, *right, group.len()))
}

fn search_next(s: Search, count: u16) -> (Stage, Step) {
    if s.flat >= FLAT_LIMIT || count >= MAX_EVALUATIONS {
        return finish(no_root(&s));
    }
    if let Some((l, m, r, tied)) = bracketed_minimum(&s.points) {
        return minimum_next(s, l, m, r, tied);
    }
    let (Some(low), Some(&last), Some(b)) =
        (lowest(&s.points), s.points.last(), first_best(&s.points))
    else {
        return finish(no_root(&s));
    };
    let before_last = s
        .points
        .len()
        .checked_sub(2)
        .and_then(|i| s.points.get(i))
        .map_or(last.x, |q| q.x);
    let known: Vec<Real> = s.points.iter().map(|q| q.x).collect();
    // Two samples with the same |f| at the lowest value: if |f| is smooth there is a
    // minimum between them, so look there once. (When every sample is equal the
    // function is flat; the flat steps deal with that.)
    let tied: Vec<Point> = s
        .points
        .iter()
        .filter(|q| q.f.abs() == low)
        .copied()
        .collect();
    let varied = tied.len() < s.points.len();
    if varied
        && let (Some(lo), Some(hi)) = (
            tied.iter().min_by_key(|q| q.x),
            tied.iter().max_by_key(|q| q.x),
        )
        && lo.x != hi.x
        && let Some(c) = real(val(lo.x).midpoint(val(hi.x))).filter(|c| !known.contains(c))
    {
        return (Stage::Search(s), Step::Evaluate(c));
    }
    // The secant goes through the best point and the best of the others with another |f|.
    let partner = s
        .points
        .iter()
        .filter(|q| q.f.abs() != low)
        .min_by_key(|q| q.f.abs())
        .copied();
    let flat_step = || {
        let (l, bl) = (val(last.x), val(before_last));
        l + FLAT_GROWTH * (l - bl)
    };
    let wanted = match partner {
        None => flat_step(),
        Some(second) => {
            let (xb, xs) = (val(b.x), val(second.x));
            let (fb, fs) = (val(b.f), val(second.f));
            let delta = -fb * (xb - xs) / (fb - fs);
            let x = xb + ACCELERATION.powi(i32::from(s.streak)) * delta;
            if x.is_finite() { x } else { flat_step() }
        }
    };
    let Some(candidate) = real(wanted) else {
        return finish(no_root(&s));
    };
    // The step may be shorter than a unit in the 10th digit: it still has a direction.
    let up = if wanted == val(b.x) {
        candidate >= b.x
    } else {
        wanted > val(b.x)
    };
    match fresh(candidate, up, &known) {
        Some(x) => (Stage::Search(s), Step::Evaluate(x)),
        None => finish(no_root(&s)),
    }
}

/// `candidate`, or the nearest number past it in the direction `up` that is not in
/// `known`; `None` if a few steps do not find one (the search has stopped moving).
fn fresh(candidate: Real, up: bool, known: &[Real]) -> Option<Real> {
    let mut x = candidate;
    for _ in 0..4 {
        if !known.contains(&x) {
            return Some(x);
        }
        x = if up { x.next_up()? } else { x.next_down()? };
    }
    None
}

/// The next sample while the minimum of |f| is bracketed by `l`, `m` and `r`; `tied`
/// samples share the lowest |f|.
fn minimum_next(mut s: Search, l: Point, m: Point, r: Point, tied: usize) -> (Stage, Step) {
    let width = r.x.minus(l.x).value;
    let (xm, wf) = (val(m.x), val(width));
    let done = |s: &Search| finish(no_root(s));
    // Three samples with the same lowest |f| inside the walls: f has stopped changing at
    // the resolution of 10 digits, so the minimum cannot be located any closer.
    if tied >= 3 {
        return done(&s);
    }
    // Near zero the width cannot be measured against |x|, so the interval must also be
    // flat: |f| at both walls within 1E−6 of |f| at the best point. That ends a minimum
    // at zero, but not a function that is still falling toward zero.
    let flat = |w: Point| val(w.f.abs()) <= val(m.f.abs()) * (1.0 + FLAT_BOTTOM);
    if wf <= MINIMUM_WIDTH * xm.abs().max(MINIMUM_FLOOR)
        && (xm.abs() >= MINIMUM_FLOOR || (flat(l) && flat(r)))
    {
        return done(&s);
    }
    if s.reference_width.is_zero() || wf <= val(s.reference_width) / 2.0 {
        s.reference_width = width;
        s.stall = 0;
    } else {
        s.stall = s.stall.saturating_add(1);
    }
    // Where |f| at the best point is far below the walls, |f| is probably heading for
    // zero at an even-order root (x⁴ near 0), where |f|'s square root is the parabola.
    let deep = val(m.f.abs()) < DEEP_MINIMUM * val(l.f.abs()).min(val(r.f.abs()));
    let vertex = (s.stall < STALL_LIMIT)
        .then(|| parabola_vertex(l, m, r, deep))
        .flatten();
    let known: Vec<Real> = s.points.iter().map(|q| q.x).collect();
    // A vertex at the best point proves nothing (a parabola can fit three samples of a
    // kinked |f| with its vertex exactly there), so the bracket is bisected instead.
    if let Some(v) = vertex
        && let Some(c) = real(v)
        && c > l.x
        && c < r.x
        && (v - xm).abs() > VERTEX_TOLERANCE * xm.abs().max(f64::MIN_POSITIVE)
        && !known.contains(&c)
    {
        return (Stage::Search(s), Step::Evaluate(c));
    }
    // Bisect the larger side of the bracket.
    let (near, far) = if val(m.x) - val(l.x) >= val(r.x) - val(m.x) {
        (l.x, m.x)
    } else {
        (m.x, r.x)
    };
    match real(val(near).midpoint(val(far))) {
        Some(c) if c > near && c < far && !known.contains(&c) => {
            (Stage::Search(s), Step::Evaluate(c))
        }
        _ => done(&s),
    }
}

/// The x of the lowest point of the parabola through `l`, `m` and `r` (by |f|, or by
/// the square root of |f| when `root` is set), if it opens upward.
fn parabola_vertex(l: Point, m: Point, r: Point, root: bool) -> Option<f64> {
    let xm = val(m.x);
    let (u, w) = (val(l.x) - xm, val(r.x) - xm);
    let shape = |p: Point| {
        let f = val(p.f).abs();
        if root { f.sqrt() } else { f }
    };
    let fm = shape(m);
    let (dl, dr) = (shape(l) - fm, shape(r) - fm);
    // f(t) = a t² + b t through (u, dl), (0, 0) and (w, dr).
    let a = (dl * w - dr * u) / (u * w * (u - w));
    let b = (dl - a * u * u) / u;
    let vertex = xm - b / (2.0 * a);
    // A vertex within rounding error of zero is zero.
    let scale = val(l.x).abs().max(xm.abs()).max(val(r.x).abs());
    let vertex = if vertex.abs() <= 1e-14 * scale {
        0.0
    } else {
        vertex
    };
    (a > 0.0 && vertex.is_finite()).then_some(vertex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_a_closure() {
        // x² − 3x − 10 from the estimates 0 and 10 (Owner's Handbook p. 181).
        let f = |x: Real| {
            let x = x.to_f64();
            Real::from_f64(x * x - 3.0 * x - 10.0).unwrap().value
        };
        let mut solver = Solver::new(Real::ZERO, Real::from_scaled(false, 10, 0));
        let solution = loop {
            match solver.feed(f(solver.pending())) {
                Step::Evaluate(_) => {}
                Step::Done(solution) => break solution,
            }
        };
        assert!(solution.root);
        assert_eq!(solution.x.to_f64(), 5.0);
    }

    fn r(x: f64) -> Real {
        Real::from_f64(x).unwrap().value
    }

    /// Runs the solver on `f` (evaluated in `f64`, then rounded to 10 digits like the
    /// calculator does) and returns the solution with the number of evaluations.
    fn solve(f: impl Fn(f64) -> f64, first: f64, second: f64) -> (Solution, u16) {
        let mut solver = Solver::new(r(first), r(second));
        let mut seen = std::collections::HashSet::new();
        loop {
            let x = solver.pending();
            assert!(seen.insert(x.to_string()), "{x} evaluated twice");
            match solver.feed(r(f(val(x)))) {
                Step::Evaluate(next) => assert!(next.abs() <= r(9.999_999_999e99)),
                Step::Done(s) => return (s, solver.evaluations()),
            }
        }
    }

    fn f_of(f: &impl Fn(f64) -> f64, x: Real) -> Real {
        r(f(val(x)))
    }

    #[test]
    fn next_estimates_follow_the_single_estimate_rule() {
        let two = |x: f64| moved_estimate(r(x)).to_f64();
        assert_eq!(two(0.0), 1e-7);
        assert_eq!(two(10.0), 10.00001);
        assert_eq!(two(-10.0), -10.00001);
        assert_eq!(two(1.234_567_8), 1.234_568_8);
        assert_eq!(two(9.999_999_999), 10.000001);
        let max = Real::from_scaled(false, 9_999_999_999, 90);
        assert!(moved_estimate(max) < max);
        // Equal estimates: the moved one is called first, then the estimate itself
        // (measured on an original HP-15C, 2026-12-09).
        for (estimate, moved) in [(5.0, 5.000001), (-5.0, -5.000001), (0.0, 1e-7)] {
            let mut solver = Solver::new(r(estimate), r(estimate));
            assert_eq!(solver.pending(), r(moved));
            assert_eq!(solver.feed(r(1.0)), Step::Evaluate(r(estimate)));
        }
        // Different estimates: Y first, then X.
        let mut solver = Solver::new(r(5.0), r(7.0));
        assert_eq!(solver.pending(), r(5.0));
        assert_eq!(solver.feed(r(1.0)), Step::Evaluate(r(7.0)));
    }

    #[test]
    fn finds_the_roots_of_a_quadratic_exactly() {
        let q = |x: f64| x * x - 3.0 * x - 10.0;
        for (a, b, root) in [(0.0, 10.0, 5.0), (0.0, -10.0, -2.0), (10.0, 0.0, 5.0)] {
            let (s, n) = solve(q, a, b);
            assert!(s.root, "{a} {b}");
            assert_eq!(s.x.to_f64(), root);
            assert!(s.f.is_zero());
            assert!(n < 40, "{n} evaluations");
            assert!(
                (s.previous.to_f64() - root).abs() < 1e-8,
                "{:?}",
                s.previous
            );
        }
    }

    #[test]
    fn a_root_found_by_sign_change_has_adjacent_ends() {
        // The shear stress with its jump at 10 (Owner's Handbook p. 227): no zero, a
        // sign change between 9.999999999 and 10.
        let shear = |x: f64| {
            if x >= 10.0 {
                1000.0
            } else {
                (3.0 * x - 45.0) * x * x + 350.0
            }
        };
        let (s, _) = solve(shear, 7.0, 14.0);
        assert!(s.root);
        assert_eq!(s.x, r(10.0));
        assert_eq!(s.previous, r(10.0).next_down().unwrap());
        assert_eq!(s.f, r(1000.0));
    }

    #[test]
    fn bracket_shrinks_to_adjacent_numbers_for_a_step_function() {
        // A jump at 1E-30 inside a bracket that spans 200 decades.
        let step = |x: f64| if x >= 1e-30 { 1.0 } else { -1.0 };
        let (s, n) = solve(step, -1e99, 1e99);
        assert!(s.root);
        assert_eq!(s.x.max(s.previous), r(1e-30));
        assert_eq!(s.x.min(s.previous), r(1e-30).next_down().unwrap());
        assert!(n < 300, "{n} evaluations");
    }

    #[test]
    fn a_pole_with_a_sign_change_is_a_root_with_a_large_value() {
        let (s, _) = solve(|x| 1.0 / (x - 3.123_456_789_5), 2.0, 4.0);
        assert!(s.root);
        assert!((s.x.to_f64() - 3.123_456_789_5).abs() < 2e-9);
        assert!(s.f.abs() > r(1e8));
    }

    #[test]
    fn smooth_functions_converge() {
        type Case = (&'static str, Box<dyn Fn(f64) -> f64>, f64, f64, f64);
        let cases: [Case; 5] = [
            ("exp", Box::new(|x| x.exp() - 2.0), 0.0, 1.0, 2f64.ln()),
            (
                "cos",
                Box::new(f64::cos),
                1.0,
                2.0,
                std::f64::consts::FRAC_PI_2,
            ),
            (
                "cubic",
                Box::new(|x| x * x * x - 2.0),
                1.0,
                2.0,
                2f64.cbrt(),
            ),
            ("far", Box::new(|x| x - 123_456.0), 0.0, 1.0, 123_456.0),
            ("log", Box::new(|x| x.ln() - 20.0), 1.0, 2.0, 20f64.exp()),
        ];
        for (name, f, a, b, root) in cases {
            let (s, n) = solve(&f, a, b);
            assert!(s.root, "{name}");
            assert!(
                (s.x.to_f64() - root).abs() <= root.abs() * 3e-9,
                "{name}: {:?}",
                s.x
            );
            assert!(n < 80, "{name}: {n} evaluations");
        }
    }

    #[test]
    fn the_ridget_and_the_box_problems() {
        // Owner's Handbook pp. 184-185 and 189-191.
        let ridget = |t: f64| 5000.0 * (1.0 - (-t / 20.0).exp()) - 200.0 * t;
        let (s, _) = solve(ridget, 5.0, 6.0);
        assert!(s.root && (s.x.to_f64() - 9.2843).abs() < 5e-5);
        assert!(f_of(&ridget, s.x).abs() < r(1e-4));
        let sheet = |x: f64| 4.0 * ((x - 6.0) * x + 8.0) * x - 7.5;
        for (a, b, root) in [(1.0, 2.0, 1.5), (3.0, 4.0, 4.2026), (0.0, 1.0, 0.2974)] {
            let (s, _) = solve(sheet, a, b);
            assert!(s.root && (s.x.to_f64() - root).abs() < 5e-5, "{a} {b}");
        }
    }

    #[test]
    fn a_root_at_the_first_estimate_stops_at_once() {
        let (s, n) = solve(|x| x - 3.0, 3.0, 4.0);
        assert!(s.root && n == 1);
        assert_eq!((s.x, s.previous), (r(3.0), r(3.0)));
        let (s, n) = solve(|x| x - 4.0, 3.0, 4.0);
        assert!(s.root && n == 2);
        assert_eq!((s.x, s.previous), (r(4.0), r(4.0)));
    }

    #[test]
    fn underflow_to_zero_is_a_root() {
        // Owner's Handbook p. 223.
        let (s, n) = solve(|x| x.powi(4), 1.0, 2.0);
        assert!(s.root && s.f.is_zero(), "{s:?}");
        assert!(n <= 150, "{n} evaluations");
        let (s, n) = solve(|x| 1.0 / (x * x), 10.0, 20.0);
        assert!(s.root && s.f.is_zero(), "{s:?}");
        assert!(n <= 150, "{n} evaluations");
        assert!(s.x > r(1e40));
    }

    #[test]
    fn a_rounded_function_can_be_zero_everywhere() {
        // Owner's Handbook p. 224: the left side rounds to exactly 1E30 for small x.
        let f = |x: f64| {
            let inner = r(x.abs() + 1.0);
            let sum = r(val(inner) + 1e15);
            val(sum) * val(sum) - 1e30
        };
        let (s, _) = solve(f, 1.0, 2.0);
        assert!(s.root);
        assert_eq!(s.x, r(1.0));
    }

    #[test]
    fn the_sample_that_pins_a_minimum_is_error_8() {
        let minimum = |x: f64| (x - 2.5).powi(2) + 0.25;
        let (s, n) = solve(minimum, 0.0, 1.0);
        assert!(!s.root);
        assert!((s.x.to_f64() - 2.5).abs() < 2.5e-6, "{:?}", s.x);
        assert!(n < 60, "{n} evaluations");
        // The search stops by itself in a few steps even where |f| has a kink.
        let (s, _) = solve(|x| x.abs() + 1.0, 1.0, -1.0);
        assert!(!s.root);
        assert!((s.f.to_f64() - 1.0).abs() < 1e-9);
        // Of the samples that tie at the lowest |f|, the first sampled is the answer.
        assert_eq!(s.x, Real::ZERO);
    }

    #[test]
    fn the_absolute_value_of_a_square_has_no_root_in_ten_digits() {
        // Owner's Handbook p. 223.
        let f = |x: f64| (r(x * x).to_f64() - 5.0).abs();
        for (a, b) in [
            (0.0, 1.0),
            (2.0, 3.0),
            (-10.0, 5.0),
            (2.2, 2.3),
            (100.0, 200.0),
        ] {
            let (s, n) = solve(f, a, b);
            assert!(!s.root, "{a} {b}: {s:?}");
            assert!(n < 200, "{n} evaluations");
        }
    }

    #[test]
    fn a_convex_function_approached_from_one_side_finds_its_root() {
        // The root 5.001461921585991 is not a 10-digit number, and f is convex and
        // positive to its right, so every step lands on the same side. Two of the
        // samples near the root round to the same f.
        let (r1, r2, r3) = (
            5.001_461_921_585_991,
            -8.137_474_752_881_797,
            -5.229_009_920_025_868,
        );
        let cubic = |x: f64| (x - r1) * (x - r2) * (x - r3);
        let (s, n) = solve(cubic, 5.428_912_781_985_047, 9.144_756_516_807_337);
        assert!(s.root, "{s:?} after {n}");
        assert!((s.x.to_f64() - r1).abs() < 2e-9, "{:?}", s.x);
        assert!(n < 60, "{n} evaluations");
    }

    #[test]
    fn a_minimum_at_zero_ends_well_before_the_cap() {
        let (s, n) = solve(|x| x.cos() - 2.0, 0.0, 1.0);
        assert!(!s.root);
        assert!(n < 100, "{n} evaluations");
        assert!(s.x.to_f64().abs() < 1e-5, "{:?}", s.x);
        let (s, n) = solve(|x| x.abs().sqrt() + 1.0, 1.0, 2.0);
        assert!(!s.root);
        assert!(n < 100, "{n} evaluations");
        assert!(s.x.to_f64().abs() < 1e-5, "{:?}", s.x);
    }

    #[test]
    fn once_the_sign_has_changed_the_cap_does_not_apply() {
        // A bracket of 600 bisections' worth of lattice cannot exist, but a search that
        // has used up its evaluations before the sign change still finishes the bracket.
        let mut solver = Solver::new(r(1.0), r(2.0));
        solver.evaluations = MAX_EVALUATIONS - 2;
        solver.feed(r(1.0));
        // The sign change comes at the 500th evaluation.
        let step = solver.feed(r(-1.0));
        assert!(matches!(step, Step::Evaluate(_)), "{step:?}");
        let f = |x: Real| r(val(x) - 1.5);
        let done = loop {
            match solver.feed(f(solver.pending())) {
                Step::Evaluate(_) => {}
                Step::Done(s) => break s,
            }
        };
        assert!(done.root);
        assert!(solver.evaluations() > MAX_EVALUATIONS);
    }

    #[test]
    fn a_smooth_nonzero_minimum_ends_in_error_8_by_itself() {
        // sin x + 1.001 has minima of 0.001 at −π/2 + 2πk; the others are quadratics and
        // a cosine. Each ends well under the cap, near the minimum, with no x repeated
        // (the `solve` helper checks that).
        let sine = |x: f64| x.sin() + 1.001;
        for (a, b) in [(1.0, 2.0), (0.0, 1.0), (4.0, 5.0), (-3.0, 7.0)] {
            let (s, n) = solve(sine, a, b);
            assert!(!s.root, "{a} {b}");
            assert!(n < 60, "{a} {b}: {n} evaluations");
            assert!((s.f.to_f64() - 0.001).abs() < 1e-8, "{a} {b}: {s:?}");
            let k = ((s.x.to_f64() + std::f64::consts::FRAC_PI_2) / std::f64::consts::TAU).round();
            let at = std::f64::consts::TAU * k - std::f64::consts::FRAC_PI_2;
            assert!(
                (s.x.to_f64() - at).abs() < 1e-5 * at.abs().max(1.0),
                "{a} {b}: {:?}",
                s.x
            );
        }
        let (s, n) = solve(|x| x * x - 2.0 * x + 3.0, 0.0, 5.0);
        assert!(!s.root && n < 60, "{s:?} after {n}");
        assert!((s.x.to_f64() - 1.0).abs() < 1e-5, "{:?}", s.x);
        let (s, n) = solve(|x| x.cos() + 1.5, 1.0, 2.0);
        assert!(!s.root && n < 60, "{s:?} after {n}");
        assert!((s.f.to_f64() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn constant_functions_end_the_search() {
        let (s, n) = solve(|_| 7.0, 1.0, 2.0);
        assert!(!s.root);
        assert_eq!(s.f, r(7.0));
        assert!(n <= 10, "{n} evaluations");
    }

    #[test]
    fn the_function_of_the_asymptote_example() {
        // Owner's Handbook pp. 231-233.
        let g = |x: f64| {
            let a = x.abs();
            3.0 + (-a / 10.0).exp() - 2.0 * (x * x * (-a).exp()).exp()
        };
        let (s, _) = solve(g, 10.0, moved_estimate(r(10.0)).to_f64());
        assert!(!s.root);
        assert!((s.f.to_f64() - 1.0).abs() < 1e-4, "{s:?}");
        assert!(s.x > r(100.0));
        let (s, _) = solve(g, 1.0, moved_estimate(r(1.0)).to_f64());
        assert!(!s.root);
        // The true minimum of |f| is 0.378427 at 2.0915; the Handbook's search stops
        // earlier, at 2.1213 (0.3788).
        assert!((s.x.to_f64() - 2.0915).abs() < 5e-4, "{:?}", s.x);
        assert!((s.f.to_f64() - 0.378_427).abs() < 1e-5);
        let (s, _) = solve(g, 1e-20, moved_estimate(r(1e-20)).to_f64());
        assert!(!s.root);
        assert_eq!(s.f, r(2.0));
    }

    #[test]
    fn x_stays_in_range() {
        // f grows and shrinks without crossing zero: the steps head for the overflow.
        let (s, _) = solve(|x| 1.0 + 1.0 / (1.0 + x * x), 1.0, 2.0);
        assert!(!s.root);
        let (s, _) = solve(|x| x.exp().min(1e99) + 1.0, 0.0, 1.0);
        assert!(!s.root);
        let (s, _) = solve(f64::exp, -1.0, 0.0);
        assert!(!s.root || s.f.is_zero());
    }

    #[test]
    fn the_cap_ends_a_search_that_never_settles() {
        // |f| shrinks forever but never reaches zero or a minimum.
        let (s, n) = solve(|x| 1.0 / x.abs().max(1e-300) + 1e-9 * x.sin(), 1.0, 2.0);
        assert!(!s.root || n <= MAX_EVALUATIONS);
        assert!(n <= MAX_EVALUATIONS);
    }

    #[test]
    fn a_finished_solver_repeats_its_answer() {
        let mut solver = Solver::new(r(1.0), r(2.0));
        let first = solver.feed(Real::ZERO);
        assert!(matches!(first, Step::Done(_)));
        assert_eq!(solver.feed(r(5.0)), first);
        assert_eq!(solver.evaluations(), 1);
    }

    #[test]
    fn the_wide_bracket_of_two_signs_finds_a_root_near_zero() {
        let (s, _) = solve(|x| x - 3e-40, -1e60, 1e60);
        assert!(s.root);
        assert_eq!(s.x, r(3e-40));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_solver_round_trips_and_rejects_impossible_states() {
        // Still searching for a sign change: f stays positive.
        let mut solver = Solver::new(r(1.0), r(2.0));
        let f = |x: f64| x * x + 1.0;
        for _ in 0..3 {
            let x = solver.pending();
            solver.feed(f_of(&f, x));
        }
        let json = serde_json::to_string(&solver).unwrap();
        let back: Solver = serde_json::from_str(&json).unwrap();
        assert_eq!(back, solver);
        assert!(json.contains("Search"), "{json}");
        let too_many = json.replacen("\"evaluations\":3", "\"evaluations\":501", 1);
        assert_ne!(too_many, json);
        assert!(serde_json::from_str::<Solver>(&too_many).is_err());
        // A bracket with both ends of one sign.
        let mut s = Solver::new(r(0.0), r(10.0));
        s.feed(r(-10.0));
        s.feed(r(60.0));
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("Bracket"), "{json}");
        assert!(serde_json::from_str::<Solver>(&json).is_ok());
        // A bracket may have taken more evaluations than the cap; a search may not.
        let late = json.replace("\"evaluations\":2", "\"evaluations\":900");
        assert_ne!(late, json);
        let back: Solver = serde_json::from_str(&late).unwrap();
        assert_eq!(back.evaluations(), 900);
        let flipped = json.replacen("\"negative\":true", "\"negative\":false", 1);
        assert_ne!(flipped, json);
        assert!(serde_json::from_str::<Solver>(&flipped).is_err());
    }
}
