//! Linear algebra on row-major slices of [`Real`]: products, residual, norms, LU
//! decomposition, determinant, solving, inverse and the rearrangements of complex
//! matrices.
//!
//! Nothing here knows about the calculator. A matrix is a slice of `rows * cols` numbers,
//! row by row; a slice that is too short reads as zeros past its end, so no function
//! panics on inconsistent sizes (the caller checks them).
//!
//! The HP-15C does its matrix arithmetic with more digits than it stores (Owner's
//! Handbook p. 159: the residual exists to correct an inverse, which only works if the
//! products are not rounded early). Every element computed here is therefore one
//! [`Accumulator`] sum, formed exactly and rounded once to 10 digits, and later steps use
//! the stored 10-digit values. The exact digits of the real calculator's internal
//! working are not documented; this is the most accurate reading of the Handbooks.
//!
//! An overflow of a final element clamps it to `±9.999999999E99` and is reported in
//! [`Arith::overflow`], like any other function. A result below `1E-99` becomes 0.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};

/// Decimal limbs of the accumulator: base 10^18.
const BASE: u64 = 1_000_000_000_000_000_000;
const BASE_DIGITS: usize = 18;
/// Limbs held: 540 digits, a little more than the span of a product of two `Real`s.
const LIMBS: usize = 30;
/// Exponent of the last digit of limb 0. A product of two `Real`s has its last digit at
/// `10^-216` at the lowest.
const LOW_EXP: i32 = -216;
/// Digits kept of the sum when it is rounded, divided or square-rooted.
const KEPT_DIGITS: usize = 27;

type Limbs = [u64; LIMBS];

fn pow10(n: u32) -> u128 {
    10u128.saturating_pow(n)
}

/// Adds `v` to the limbs starting at limb `at`. Anything past the last limb is dropped.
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

/// `a − b` for `a ≥ b`.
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

/// A sum of products of `Real`s, kept exactly.
///
/// Terms are added as exact integers on a fixed decimal grid, so there is no rounding and
/// no loss to cancellation until the sum is turned into a `Real` (or divided, or
/// square-rooted) by one of the finishing methods. The grid covers every product of two
/// `Real`s, about `1E-198` to `1E199`, and many of them.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::Accumulator;
/// use hp15c_core::Real;
///
/// let r = |m: u64, e: i32| Real::from_scaled(false, m, e);
/// // 1E20·1 + 1·1 − 1E20·1 is 1 exactly, where rounding each step would give 0.
/// let mut sum = Accumulator::new();
/// sum.add_product(r(1, 20), r(1, 0));
/// sum.add_product(r(1, 0), r(1, 0));
/// sum.sub_product(r(1, 20), r(1, 0));
/// assert_eq!(sum.round().value, r(1, 0));
/// ```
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
    /// A sum of zero.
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

    /// Adds `x`.
    pub fn add_real(&mut self, x: Real) {
        self.add_term(
            x.is_negative(),
            u128::from(x.mantissa()),
            i32::from(x.exponent()) - 9,
        );
    }

    /// Subtracts `x`.
    pub fn sub_real(&mut self, x: Real) {
        self.add_real(x.negated());
    }

    /// Adds the exact product `a·b`.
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

    /// Subtracts the exact product `a·b`.
    pub fn sub_product(&mut self, a: Real, b: Real) {
        self.add_product(a.negated(), b);
    }

    /// The sum as sign, a 27-digit integer in `10^26..10^27` and the exponent of its last
    /// digit, or `None` for zero. Digits beyond the 27th are cut off, which cannot change
    /// the rounding to 10 digits because that looks only at the 11th.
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

    /// The sum rounded once to 10 digits, half away from zero. An overflow clamps and is
    /// reported; a sum below `1E-99` is 0.
    pub fn round(&self) -> Arith {
        match self.leading() {
            Some((negative, n, exp10)) => Real::from_wide(negative, n, exp10),
            None => exact(Real::ZERO),
        }
    }

    /// The sum divided by `divisor`, rounded once to 10 digits.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] (Error 0) if `divisor` is zero.
    pub fn divided_by(&self, divisor: Real) -> Result<Arith, Error> {
        if divisor.is_zero() {
            return Err(Error::ImproperMath);
        }
        let Some((negative, n, exp10)) = self.leading() else {
            return Ok(exact(Real::ZERO));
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

    /// The square root of the sum, rounded once to 10 digits. A negative sum gives 0
    /// (the callers add squares only).
    pub fn sqrt(&self) -> Arith {
        let Some((false, mut n, mut exp10)) = self.leading() else {
            return exact(Real::ZERO);
        };
        if exp10.rem_euclid(2) == 1 {
            n *= 10;
            exp10 -= 1;
        }
        // 36 digits at most: below the 2^124 `isqrt` handles.
        n *= pow10(8);
        exp10 -= 8;
        Real::from_wide(false, isqrt(n), exp10 / 2)
    }
}

fn exact(value: Real) -> Arith {
    Arith {
        value,
        overflow: false,
    }
}

/// Integer square root (floor) of `n < 2^124`.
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

/// Values and the overflow flag of the elements computed together.
fn collect(values: Vec<Arith>) -> Arith<Vec<Real>> {
    Arith {
        overflow: values.iter().any(|v| v.overflow),
        value: values.into_iter().map(|v| v.value).collect(),
    }
}

/// A read-only view of a row-major matrix that reads zero outside the slice.
#[derive(Clone, Copy)]
struct Grid<'a> {
    data: &'a [Real],
    cols: usize,
}

impl Grid<'_> {
    fn at(&self, row: usize, col: usize) -> Real {
        self.data
            .get(row * self.cols + col)
            .copied()
            .unwrap_or(Real::ZERO)
    }
}

/// The product `a·b` of the `rows × inner` matrix `a` and the `inner × cols` matrix `b`,
/// each element one exact sum rounded once.
pub fn multiply(
    a: &[Real],
    rows: usize,
    inner: usize,
    b: &[Real],
    cols: usize,
) -> Arith<Vec<Real>> {
    let (ga, gb) = (
        Grid {
            data: a,
            cols: inner,
        },
        Grid { data: b, cols },
    );
    let mut out = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        for j in 0..cols {
            let mut sum = Accumulator::new();
            for k in 0..inner {
                sum.add_product(ga.at(i, k), gb.at(k, j));
            }
            out.push(sum.round());
        }
    }
    collect(out)
}

/// The product `aᵀ·b` of the transpose of the `inner × rows` matrix `a` and the
/// `inner × cols` matrix `b`, which is `rows × cols` (MATRIX 5).
pub fn transpose_multiply(
    a: &[Real],
    inner: usize,
    rows: usize,
    b: &[Real],
    cols: usize,
) -> Arith<Vec<Real>> {
    let (ga, gb) = (
        Grid {
            data: a,
            cols: rows,
        },
        Grid { data: b, cols },
    );
    let mut out = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        for j in 0..cols {
            let mut sum = Accumulator::new();
            for k in 0..inner {
                sum.add_product(ga.at(k, i), gb.at(k, j));
            }
            out.push(sum.round());
        }
    }
    collect(out)
}

/// The residual `r − a·b` (MATRIX 6): `r` is `rows × cols`, `a` is `rows × inner` and `b`
/// is `inner × cols`. Each element is `r` minus the whole inner product as one exact
/// sum, rounded once, which is what makes the residual of an inverse useful.
pub fn residual(
    r: &[Real],
    a: &[Real],
    rows: usize,
    inner: usize,
    b: &[Real],
    cols: usize,
) -> Arith<Vec<Real>> {
    let (gr, ga, gb) = (
        Grid { data: r, cols },
        Grid {
            data: a,
            cols: inner,
        },
        Grid { data: b, cols },
    );
    let mut out = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        for j in 0..cols {
            let mut sum = Accumulator::new();
            sum.add_real(gr.at(i, j));
            for k in 0..inner {
                sum.sub_product(ga.at(i, k), gb.at(k, j));
            }
            out.push(sum.round());
        }
    }
    collect(out)
}

/// The transpose of the `rows × cols` matrix `a`, which is `cols × rows`.
pub fn transpose(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    (0..cols)
        .flat_map(|j| (0..rows).map(move |i| (i, j)))
        .map(|(i, j)| g.at(i, j))
        .collect()
}

/// The ZP form of the ZC matrix `a`, which is `rows × cols` with `cols` even: the
/// real parts of every row go to the top `rows` rows and the imaginary parts to the
/// `rows` rows below, so the result is `2·rows × cols/2` (Py,x with a descriptor,
/// Owner's Handbook p. 163). An odd `cols` ignores its last column.
pub fn zc_to_zp(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let n = cols / 2;
    let part =
        |offset: usize| (0..rows).flat_map(move |i| (0..n).map(move |j| g.at(i, 2 * j + offset)));
    part(0).chain(part(1)).collect()
}

/// The ZC form of the ZP matrix `a`, which is `rows × cols` with `rows` even: the
/// inverse of [`zc_to_zp`], giving `rows/2 × 2·cols` (Cy,x with a descriptor, p. 163).
/// An odd `rows` ignores its last row.
pub fn zp_to_zc(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let m = rows / 2;
    (0..m)
        .flat_map(|i| (0..cols).flat_map(move |j| [g.at(i, j), g.at(m + i, j)]))
        .collect()
}

/// The Z̃ form `[[X, −Y], [Y, X]]` of the ZP matrix `a`, which is `rows × cols` with
/// `rows` even, giving `rows × 2·cols` (MATRIX 2, p. 164). An odd `rows` ignores its
/// last row.
pub fn zp_to_tilde(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let m = rows / 2;
    let row = |i: usize| {
        // Row `i` of the top half is `x, −y` and of the bottom half `y, x`, where
        // x and y are rows `i` and `m + i` of `a`.
        let (x, y) = (i, m + i);
        (0..cols)
            .map(move |j| g.at(x, j))
            .chain((0..cols).map(move |j| g.at(y, j).negated()))
    };
    let below = |i: usize| {
        let (x, y) = (i, m + i);
        (0..cols)
            .map(move |j| g.at(y, j))
            .chain((0..cols).map(move |j| g.at(x, j)))
    };
    (0..m).flat_map(row).chain((0..m).flat_map(below)).collect()
}

/// The ZP form of the Z̃ matrix `a`, which is `rows × cols` with `cols` even: its left
/// `cols/2` columns (MATRIX 3, p. 164). An odd `cols` rounds the half down.
pub fn tilde_to_zp(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    (0..rows)
        .flat_map(|i| (0..cols / 2).map(move |j| g.at(i, j)))
        .collect()
}

/// The row norm of the `rows × cols` matrix `a`: the largest sum of the absolute values
/// of one row (MATRIX 7). Each row sum is exact, then rounded once.
pub fn row_norm(a: &[Real], rows: usize, cols: usize) -> Arith {
    let g = Grid { data: a, cols };
    let mut norm = exact(Real::ZERO);
    for i in 0..rows {
        let mut sum = Accumulator::new();
        for j in 0..cols {
            sum.add_real(g.at(i, j).abs());
        }
        let row = sum.round();
        if row.value > norm.value {
            norm = row;
        }
    }
    norm
}

/// The Frobenius norm of `a`: the square root of the sum of the squares of its elements
/// (MATRIX 8). The squares are summed exactly and the root of that sum is rounded once,
/// so an element whose square is outside the range of a `Real` still counts.
pub fn frobenius_norm(a: &[Real]) -> Arith {
    let mut sum = Accumulator::new();
    for &x in a {
        sum.add_product(x, x);
    }
    sum.sqrt()
}

/// What replaces a zero pivot in an LU decomposition.
///
/// `column_max` is the element of largest absolute value in that column of the matrix as it
/// was before the decomposition started. The replacement is `10^-10` times the power of
/// ten of that element, so `10^(e - 10)` for an element with decimal exponent `e`, or `1E-99`
/// if the element is 0 or the result is below `1E-99`. A pivot is therefore never zero, and
/// a singular matrix still decomposes (Advanced Functions Handbook pp. 99 and 100: the
/// determinant is 0 only by underflow). Measured on an original HP-15C (2026-12-09): the
/// 2 × 2 matrix of 2s has the determinant 2E-10 (a pivot of 1E-10) and the matrix of 50s
/// has 5E-8 (a pivot of 1E-9). All the elements were equal there, so that the element
/// that sets the power of ten is the one of largest magnitude in the column is
/// *unverified*.
pub fn zero_pivot_replacement(column_max: Real) -> Real {
    let exponent = i32::from(column_max.abs().exponent()) - 10;
    if column_max.is_zero() || exponent < -99 {
        Real::from_scaled(false, 1, -99)
    } else {
        Real::from_scaled(false, 1, exponent)
    }
}

/// An LU decomposition: the elements in the stored form and the pivot record.
///
/// `elements` holds U on and above the diagonal and the multipliers of L below it, in
/// the order of the rows after the interchanges (Advanced Functions Handbook p. 83).
/// `pivots[j]` is the row chosen as pivot, and exchanged with row `j`, when column `j` was
/// reduced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lu {
    /// The `n × n` elements, row by row.
    pub elements: Vec<Real>,
    /// One entry per row: entry `j` is from `j` to `n - 1`.
    pub pivots: Vec<usize>,
}

/// Decomposes the `n × n` matrix `a` into L and U by Doolittle's method with partial
/// pivoting.
///
/// Column by column, each element of U and each candidate pivot is `a` minus an exact sum
/// of products of stored elements, rounded once to 10 digits. The pivot is the candidate
/// of largest magnitude, the lowest row on a tie; the rows are exchanged and the
/// candidates below it are divided by it. Each multiplier of L is the unrounded sum of its
/// candidate divided by the pivot and rounded once, not the rounded candidate divided
/// again. A zero pivot (found on the rounded candidate) is replaced by
/// [`zero_pivot_replacement`], and the multipliers are divided by the replacement.
pub fn lu_decompose(a: &[Real], n: usize) -> Arith<Lu> {
    let source = Grid { data: a, cols: n };
    let column_max: Vec<Real> = (0..n)
        .map(|j| {
            (0..n)
                .map(|i| source.at(i, j).abs())
                .fold(Real::ZERO, |m, x| if x > m { x } else { m })
        })
        .collect();
    let mut w: Vec<Real> = (0..n)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .map(|(i, j)| source.at(i, j))
        .collect();
    let mut pivots = Vec::with_capacity(n);
    let mut overflow = false;
    for j in 0..n {
        // The unrounded candidate sums of the rows from `j` down.
        let mut candidates: Vec<Accumulator> = vec![Accumulator::new(); n];
        let at =
            |w: &[Real], r: usize, c: usize| w.get(r * n + c).copied().or_invariant(Real::ZERO);
        // The elements of U above the diagonal, then the candidate pivots from the
        // diagonal down: both are `a` minus the products of the columns to the left.
        for i in 0..n {
            let mut sum = Accumulator::new();
            sum.add_real(at(&w, i, j));
            for k in 0..i.min(j) {
                sum.sub_product(at(&w, i, k), at(&w, k, j));
            }
            if let Some(e) = w.get_mut(i * n + j) {
                let rounded = sum.round();
                overflow |= rounded.overflow;
                *e = rounded.value;
            }
            if let Some(c) = candidates.get_mut(i) {
                *c = sum;
            }
        }
        let mut pivot_row = j;
        for i in j + 1..n {
            if at(&w, i, j).abs() > at(&w, pivot_row, j).abs() {
                pivot_row = i;
            }
        }
        if pivot_row != j {
            for c in 0..n {
                w.swap(j * n + c, pivot_row * n + c);
            }
            candidates.swap(j, pivot_row);
        }
        pivots.push(pivot_row);
        if at(&w, j, j).is_zero()
            && let Some(e) = w.get_mut(j * n + j)
        {
            *e = zero_pivot_replacement(column_max.get(j).copied().or_invariant(Real::ZERO));
        }
        let pivot = at(&w, j, j);
        for i in j + 1..n {
            // A pivot is never zero here, so the division cannot fail.
            if let Some(Ok(q)) = candidates.get(i).map(|c| c.divided_by(pivot))
                && let Some(e) = w.get_mut(i * n + j)
            {
                overflow |= q.overflow;
                *e = q.value;
            }
        }
    }
    Arith {
        value: Lu {
            elements: w,
            pivots,
        },
        overflow,
    }
}

/// The determinant of the matrix whose LU decomposition is `lu` with the pivot record
/// `pivots`: the product of the diagonal, negated for each column `j` (the last included)
/// whose entry `pivots[j]` is not `j`.
///
/// The product of the mantissas is formed exactly (decimal limbs times a `u64`) with a
/// separate exponent, so factors outside the range of a `Real` do not overflow or
/// underflow while the final value is in range, and it is rounded once.
pub fn determinant(lu: &[Real], pivots: &[usize], n: usize) -> Arith {
    let g = Grid { data: lu, cols: n };
    let mut negative = pivots.iter().enumerate().filter(|&(j, &p)| p != j).count() % 2 == 1;
    // Base-1e18 limbs, least significant first.
    let mut limbs: Vec<u64> = vec![1];
    let mut exp10: i32 = 0;
    for j in 0..n {
        let p = g.at(j, j);
        if p.is_zero() {
            return exact(Real::ZERO);
        }
        negative ^= p.is_negative();
        exp10 += i32::from(p.exponent()) - 9;
        let mut carry: u128 = 0;
        for limb in &mut limbs {
            let v = u128::from(*limb) * u128::from(p.mantissa()) + carry;
            *limb = u64::try_from(v % u128::from(BASE)).or_invariant(0);
            carry = v / u128::from(BASE);
        }
        while carry > 0 {
            limbs.push(u64::try_from(carry % u128::from(BASE)).or_invariant(0));
            carry /= u128::from(BASE);
        }
    }
    let mut digits = String::new();
    for (i, limb) in limbs.iter().rev().enumerate() {
        if i == 0 {
            digits += &limb.to_string();
        } else {
            digits += &format!("{limb:0width$}", width = BASE_DIGITS);
        }
    }
    let kept = digits.len().min(KEPT_DIGITS);
    let leading: u128 = digits
        .get(..kept)
        .and_then(|d| d.parse().ok())
        .or_invariant(0);
    let dropped = i32::try_from(digits.len() - kept).or_invariant(0);
    Real::from_wide(negative, leading, exp10 + dropped)
}

/// Solves `A·X = B` for the `n × cols` matrix `X`, where `A` is given by its LU
/// decomposition `lu` and pivot record `pivots` and `b` is `n × cols`.
///
/// `b` is permuted by the row exchanges of every column but the last (rows `j` and
/// `pivots[j]` for `j` from 0 to `n - 2`, in order; the last entry is ignored, as in the
/// original HP-15C firmware, run in a microcode simulator, 2026-12-13). Forward
/// substitution (L has a unit diagonal) and back substitution then give the columns of
/// `X`. Each solved element is one exact sum, divided by the diagonal element of U in the
/// back substitution, and rounded once to 10 digits before later elements use it.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] (Error 0) if a diagonal element of U is zero. A
/// decomposition made by [`lu_decompose`] has none; a 0 written to a diagonal element of a
/// matrix in LU form can.
pub fn solve(
    lu: &[Real],
    pivots: &[usize],
    n: usize,
    b: &[Real],
    cols: usize,
) -> Result<Arith<Vec<Real>>, Error> {
    let l = Grid { data: lu, cols: n };
    let source = Grid { data: b, cols };
    let mut x: Vec<Real> = (0..n)
        .flat_map(|i| (0..cols).map(move |j| (i, j)))
        .map(|(i, j)| source.at(i, j))
        .collect();
    for (j, &p) in pivots.iter().enumerate().take(n.saturating_sub(1)) {
        if p < n {
            for c in 0..cols {
                x.swap(j * cols + c, p * cols + c);
            }
        }
    }
    let mut overflow = false;
    let at = |x: &[Real], r: usize, c: usize| x.get(r * cols + c).copied().or_invariant(Real::ZERO);
    for c in 0..cols {
        for i in 0..n {
            let mut sum = Accumulator::new();
            sum.add_real(at(&x, i, c));
            for k in 0..i {
                sum.sub_product(l.at(i, k), at(&x, k, c));
            }
            let r = sum.round();
            overflow |= r.overflow;
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = r.value;
            }
        }
        for i in (0..n).rev() {
            let mut sum = Accumulator::new();
            sum.add_real(at(&x, i, c));
            for k in i + 1..n {
                sum.sub_product(l.at(i, k), at(&x, k, c));
            }
            let q = sum.divided_by(l.at(i, i))?;
            overflow |= q.overflow;
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = q.value;
            }
        }
    }
    Ok(Arith { value: x, overflow })
}

/// `scale · A⁻¹` for the matrix `A` given by its LU decomposition and pivot record: the
/// solution of `A·X = scale·I`. The inverse is `scale = 1`.
///
/// # Errors
///
/// As [`solve`].
pub fn scaled_inverse(
    lu: &[Real],
    pivots: &[usize],
    n: usize,
    scale: Real,
) -> Result<Arith<Vec<Real>>, Error> {
    let identity: Vec<Real> = (0..n)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .map(|(i, j)| if i == j { scale } else { Real::ZERO })
        .collect();
    solve(lu, pivots, n, &identity, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: f64) -> Real {
        Real::from_f64(v).unwrap().value
    }

    fn rs(values: &[f64]) -> Vec<Real> {
        values.iter().map(|&v| r(v)).collect()
    }

    fn e(mantissa: u64, exp10: i32) -> Real {
        Real::from_scaled(false, mantissa, exp10)
    }

    fn values(x: &[Real]) -> Vec<f64> {
        x.iter().map(|v| v.to_f64()).collect()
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
    fn accumulator_rounds_half_away_from_zero_and_clamps() {
        let mut sum = Accumulator::new();
        sum.add_real(e(1, 0));
        sum.add_real(e(5, -10)); // 1.0000000005
        assert_eq!(sum.round().value, e(1_000_000_001, -9));
        let mut sum = Accumulator::new();
        sum.sub_real(e(1, 0));
        sum.sub_real(e(5, -10));
        assert_eq!(sum.round().value, e(1_000_000_001, -9).negated());
        let mut sum = Accumulator::new();
        sum.add_product(e(5, 60), e(5, 60));
        let out = sum.round();
        assert!(out.overflow);
        assert_eq!(out.value, e(9_999_999_999, 90));
        let mut sum = Accumulator::new();
        sum.add_product(e(1, -60), e(1, -60));
        assert_eq!(sum.round(), exact(Real::ZERO));
        assert_eq!(Accumulator::new().round(), exact(Real::ZERO));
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
            sum.divided_by(e(3, 0).negated()).unwrap().value,
            e(3_333_333_333, -10).negated()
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
    fn frobenius_norm_of_elements_whose_squares_overflow() {
        // 64 elements of 1E60: the squares are 1E120, outside the range of a Real, but
        // the norm is 8E60.
        let a = vec![e(1, 60); 64];
        assert_eq!(frobenius_norm(&a), exact(e(8, 60)));
        assert_eq!(frobenius_norm(&rs(&[3.0, 4.0])), exact(e(5, 0)));
        assert_eq!(frobenius_norm(&[]), exact(Real::ZERO));
        // A tiny norm: 3E-60 and 4E-60 give 5E-60.
        assert_eq!(frobenius_norm(&[e(3, -60), e(4, -60)]), exact(e(5, -60)));
    }

    #[test]
    fn row_norm_is_the_largest_row_sum() {
        let a = rs(&[1.0, -2.0, 3.0, -4.0, 0.5, 0.25]);
        assert_eq!(row_norm(&a, 2, 3), exact(r(6.0)));
        assert_eq!(row_norm(&a, 3, 2), exact(r(7.0)));
        assert_eq!(row_norm(&[], 0, 0), exact(Real::ZERO));
    }

    #[test]
    fn products_residual_and_transpose() {
        let a = rs(&[1.0, 2.0, 3.0, 4.0, 5.0, 9.0]); // 2×3
        let b = rs(&[1.0, 4.0, 2.0, 5.0, 3.0, 9.0]); // 3×2
        assert_eq!(
            values(&multiply(&a, 2, 3, &b, 2).value),
            [14.0, 41.0, 41.0, 122.0]
        );
        // AᵀA is 3×3.
        let ata = transpose_multiply(&a, 2, 3, &a, 3).value;
        assert_eq!(
            values(&ata),
            [17.0, 22.0, 39.0, 22.0, 29.0, 51.0, 39.0, 51.0, 90.0]
        );
        assert_eq!(values(&transpose(&a, 2, 3)), [1.0, 4.0, 2.0, 5.0, 3.0, 9.0]);
        let res = residual(&rs(&[14.0, 41.0, 41.0, 123.0]), &a, 2, 3, &b, 2).value;
        assert_eq!(values(&res), [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn residual_rounds_once() {
        // r − a·b with a·b = 1 + 2E-10 + 1E-20: rounding the product first would lose
        // the 1E-20 that the residual keeps.
        let a = [e(1_000_000_001, -9)];
        let r = [e(1_000_000_002, -9)];
        // 1.000000001² = 1.000000002000000001, so the residual is −1E-18.
        let out = residual(&r, &a, 1, 1, &a, 1);
        assert_eq!(out.value, [e(1, -18).negated()]);
    }

    #[test]
    fn lu_of_the_handbook_examples() {
        // Advanced Functions Handbook p. 82: [[2, 3], [1, 1]].
        let lu = lu_decompose(&rs(&[2.0, 3.0, 1.0, 1.0]), 2).value;
        assert_eq!(values(&lu.elements), [2.0, 3.0, 0.5, -0.5]);
        assert_eq!(lu.pivots, [0, 1]);
        assert_eq!(determinant(&lu.elements, &lu.pivots, 2).value, r(-1.0));
        // pp. 98-99: [[0, 1], [1, 2]] needs one interchange.
        let lu = lu_decompose(&rs(&[0.0, 1.0, 1.0, 2.0]), 2).value;
        assert_eq!(values(&lu.elements), [1.0, 2.0, 0.0, 1.0]);
        assert_eq!(lu.pivots, [1, 1]);
        assert_eq!(determinant(&lu.elements, &lu.pivots, 2).value, r(-1.0));
        // [[3, 3], [1, 1]] is singular: the second pivot is 1E-10.
        let lu = lu_decompose(&rs(&[3.0, 3.0, 1.0, 1.0]), 2).value;
        assert_eq!(
            lu.elements,
            [e(3, 0), e(3, 0), e(3_333_333_333, -10), e(1, -10)]
        );
        assert_eq!(determinant(&lu.elements, &lu.pivots, 2).value, e(3, -10));
    }

    #[test]
    fn a_zero_pivot_is_perturbed() {
        // pp. 99-100: [[3, 3], [1, .9999999999]] has a zero pivot U22, which becomes
        // 10^-10 times the power of ten of the largest element of its column (3).
        let a = [e(3, 0), e(3, 0), e(1, 0), e(9_999_999_999, -10)];
        let lu = lu_decompose(&a, 2).value;
        assert_eq!(lu.elements[3], e(1, -10));
        // The all-zero matrix gets 1E-99 pivots.
        let lu = lu_decompose(&[Real::ZERO; 4], 2).value;
        assert_eq!(lu.elements, [e(1, -99), Real::ZERO, Real::ZERO, e(1, -99)]);
        assert_eq!(lu.pivots, [0, 1]);
        // The replacement itself.
        assert_eq!(zero_pivot_replacement(e(3, 0)), e(1, -10));
        assert_eq!(zero_pivot_replacement(e(2, 0)), e(1, -10));
        assert_eq!(zero_pivot_replacement(e(5, 1)), e(1, -9));
        assert_eq!(zero_pivot_replacement(e(9_999_999_999, -9)), e(1, -10));
        assert_eq!(zero_pivot_replacement(e(5, 0).negated()), e(1, -10));
        assert_eq!(zero_pivot_replacement(Real::ZERO), e(1, -99));
        assert_eq!(zero_pivot_replacement(e(1, -89)), e(1, -99));
        assert_eq!(zero_pivot_replacement(e(1, -90)), e(1, -99));
        assert_eq!(zero_pivot_replacement(e(1, 99)), e(1, 89));
    }

    #[test]
    fn pivot_choice_ties_go_to_the_lowest_row() {
        // Candidates 2 and −2: the first row stays.
        let lu = lu_decompose(&rs(&[2.0, 1.0, -2.0, 1.0]), 2).value;
        assert_eq!(lu.pivots, [0, 1]);
        // 1 then 5 then 5 in column 1: row 1 (the first 5) is chosen.
        let lu = lu_decompose(&rs(&[1.0, 0.0, 0.0, 5.0, 1.0, 0.0, 5.0, 0.0, 1.0]), 3).value;
        assert_eq!(lu.pivots[0], 1);
    }

    #[test]
    fn determinant_survives_intermediate_overflow() {
        let diag = |d: [Real; 3]| {
            let mut m = [Real::ZERO; 9];
            m[0] = d[0];
            m[4] = d[1];
            m[8] = d[2];
            m
        };
        let a = diag([e(1, 60), e(1, 60), e(1, -60)]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(determinant(&lu.elements, &lu.pivots, 3), exact(e(1, 60)));
        // The same with the small factor first: no underflow on the way.
        let a = diag([e(1, -60), e(1, 60), e(1, 60)]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(determinant(&lu.elements, &lu.pivots, 3), exact(e(1, 60)));
        // A result out of range still overflows or underflows.
        let a = diag([e(1, 60), e(1, 60), e(1, 60)]);
        let lu = lu_decompose(&a, 3).value;
        assert!(determinant(&lu.elements, &lu.pivots, 3).overflow);
        let a = diag([e(1, -60), e(1, -60), e(1, -60)]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(determinant(&lu.elements, &lu.pivots, 3), exact(Real::ZERO));
        // Signs: a negative pivot and an interchange.
        let lu = lu_decompose(&rs(&[0.0, 2.0, -3.0, 1.0]), 2).value;
        assert_eq!(determinant(&lu.elements, &lu.pivots, 2).value, r(6.0));
    }

    #[test]
    fn determinant_is_rounded_once() {
        // The exact product is 10000.000005, which rounds to 1.000000001E4. Truncating the
        // running product would give 1.000000000E4.
        let d = [
            "6.103515625",
            "1.220703125",
            "1.220703125",
            "6.103515625",
            "8.589934592",
            "1.048576",
            "3",
            "6.66666667",
        ];
        let mut a = vec![Real::ZERO; 64];
        for (k, v) in d.iter().enumerate() {
            a[k * 9] = r(v.parse().unwrap());
        }
        let lu = lu_decompose(&a, 8).value;
        assert_eq!(
            determinant(&lu.elements, &lu.pivots, 8).value.to_string(),
            "1.000000001E4"
        );
    }

    #[test]
    fn multipliers_are_rounded_once() {
        // The candidate L[2][1] is -5.004581391E-1 when its sum is divided before rounding;
        // dividing the rounded candidate gives ...392.
        let a = rs(&[
            -0.1235318264,
            -2.794732421,
            -2.704819483,
            0.1404088853,
            1.347125349,
            0.1714547468,
            -0.1818323236,
            0.1192092916,
            0.2408425046,
        ]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(lu.pivots, [2, 2, 2]);
        assert_eq!(lu.elements[7].to_string(), "-5.004581391E-1");
    }

    #[test]
    fn solve_and_inverse() {
        // p. 139: [[3.8, 7.2], [1.3, −.9]] x = [16.5, −22.1].
        let a = rs(&[3.8, 7.2, 1.3, -0.9]);
        let lu = lu_decompose(&a, 2).value;
        let x = solve(&lu.elements, &lu.pivots, 2, &rs(&[16.5, -22.1]), 1)
            .unwrap()
            .value;
        assert_eq!(x[0].to_string(), "-1.128873239E1");
        assert_eq!(x[1].to_string(), "8.249608762E0");
        // The inverse of [[2, 3], [1, 1]] is [[-1, 3], [1, -2]].
        let lu = lu_decompose(&rs(&[2.0, 3.0, 1.0, 1.0]), 2).value;
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 2, e(1, 0))
            .unwrap()
            .value;
        assert_eq!(values(&inv), [-1.0, 3.0, 1.0, -2.0]);
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 2, e(2, 0))
            .unwrap()
            .value;
        assert_eq!(values(&inv), [-2.0, 6.0, 2.0, -4.0]);
        // An interchange: [[0, 1], [1, 2]] has the inverse [[-2, 1], [1, 0]].
        let lu = lu_decompose(&rs(&[0.0, 1.0, 1.0, 2.0]), 2).value;
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 2, e(1, 0))
            .unwrap()
            .value;
        assert_eq!(values(&inv), [-2.0, 1.0, 1.0, 0.0]);
        // A zero on the diagonal of an edited LU form is Error 0.
        assert_eq!(
            solve(&rs(&[1.0, 1.0, 0.0, 0.0]), &[0, 1], 2, &rs(&[1.0, 1.0]), 1),
            Err(Error::ImproperMath)
        );
    }
}
