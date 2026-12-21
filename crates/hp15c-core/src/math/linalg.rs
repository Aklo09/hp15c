//! The matrix arithmetic behind the calculator's matrix operations.
//!
//! It works on row-major slices of [`Real`] and covers products, the residual, norms, LU
//! decomposition, the determinant, solving, the inverse and the rearrangements of complex
//! matrices. The functions follow the HP-15C digit for digit.
//! [`matrix_ops`](crate::matrix_ops) calls them with the dimensions of the operand
//! matrices. Start with [`multiply`], or
//! with [`lu_decompose`] followed by [`determinant`], [`solve`] or [`scaled_inverse`].
//!
//! # Matrices
//!
//! A matrix is a slice of `rows * cols` numbers, row by row. A slice that is too short
//! reads as zeros past its end, so a matrix of inconsistent size does not make a function
//! panic. The caller checks the sizes. A `pivots` slice needs an entry per column, see
//! [`scaled_inverse`].
//!
//! # Arithmetic
//!
//! The HP-15C does its matrix arithmetic with 13 digits internally and stores 10. These
//! functions follow it:
//!
//! - A product of two stored numbers is truncated toward zero to 13 digits.
//! - Two 13-digit numbers are added exactly and the sum is truncated toward zero to 13
//!   digits, except that the smaller one is dropped when its leading digit is 14 or more
//!   places below the leading digit of the larger. The smaller operand is not cut first.
//! - A sum of products is accumulated term by term in that arithmetic, in a fixed order
//!   that depends on the operation, and only the final value is rounded half away from
//!   zero to 10 digits. That is what is stored, and later steps use the stored values. A
//!   quotient or a square root is exact and rounded the same way.
//! - Scalar × matrix and matrix + matrix are single exact operations, not sums. The
//!   caller does them with [`Real`] arithmetic, except that [`scaled_inverse`] multiplies
//!   its inverse by a scalar itself.
//!
//! The order of the terms and the intermediate rounding of each operation are described
//! on its function: [`multiply`], [`residual`], [`row_norm`], [`frobenius_norm`],
//! [`lu_decompose`], [`determinant`], [`solve`] and [`scaled_inverse`]. The Owner's
//! Handbook p. 159 explains the residual by this: the unrounded products are why it can
//! correct an inverse.
//!
//! # Range
//!
//! An overflow of a final element clamps it to `±9.999999999E99` and is reported in
//! [`Arith::overflow`], like any other function. A result below `1E-99` becomes 0. The
//! 13-digit intermediate values are not range-checked.

// The arithmetic is the firmware's, found by running the HP-15C ROM in a simulator
// (2026-12-14). Its steps are methods of `Wide` in `wide.rs`: `mul13` (a product truncated
// to 13 digits), `add13` and `sub13` (the 13-digit sum and difference with the drop rule)
// and `to_real` (the final rounding to 10 digits, with the overflow clamp and the underflow
// to 0). The functions below name those steps in their bodies.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, OverflowFlag, Real};

use super::wide::Wide;

/// Returns the running 13-digit sum of the products of `pairs`, added in order from zero.
fn dot13(pairs: impl IntoIterator<Item = (Real, Real)>) -> Wide {
    pairs.into_iter().fold(Wide::ZERO, |sum, (a, b)| {
        sum.add13(Wide::from(a).mul13(Wide::from(b)))
    })
}

/// Returns `start` minus the sum of the products of `pairs`: the products are summed
/// first (`dot13`), then the sum is subtracted from `start`.
fn subtract_dot(start: Real, pairs: impl IntoIterator<Item = (Real, Real)>) -> Wide {
    Wide::from(start).sub13(dot13(pairs))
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

/// Returns the product `a·b` of the `rows × inner` matrix `a` and the `inner × cols`
/// matrix `b`.
///
/// The result has `rows × cols` elements, row by row. Each element is the 13-digit sum of
/// its products in order of increasing inner index, rounded once to 10 digits.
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
    (0..rows)
        .flat_map(|i| (0..cols).map(move |j| (i, j)))
        .map(|(i, j)| dot13((0..inner).map(|k| (ga.at(i, k), gb.at(k, j)))).to_real())
        .collect()
}

/// Returns the product `aᵀ·b` of the transpose of the `inner × rows` matrix `a` and the
/// `inner × cols` matrix `b`.
///
/// The result is `rows × cols`. It is the calculator's MATRIX 5. The sums are those of
/// [`multiply`].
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
    (0..rows)
        .flat_map(|i| (0..cols).map(move |j| (i, j)))
        .map(|(i, j)| dot13((0..inner).map(|k| (ga.at(k, i), gb.at(k, j)))).to_real())
        .collect()
}

/// Returns the residual `r − a·b`, which is the calculator's MATRIX 6.
///
/// `r` is `rows × cols`, `a` is `rows × inner` and `b` is `inner × cols`. Each element is
/// the 13-digit sum of the products as in [`multiply`], subtracted from the element of
/// `r` in 13 digits and rounded once. The sum is not rounded before the subtraction,
/// which is what makes the residual of an inverse useful.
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
    (0..rows)
        .flat_map(|i| (0..cols).map(move |j| (i, j)))
        .map(|(i, j)| {
            subtract_dot(gr.at(i, j), (0..inner).map(|k| (ga.at(i, k), gb.at(k, j)))).to_real()
        })
        .collect()
}

/// Returns the transpose of the `rows × cols` matrix `a`, which is `cols × rows`.
pub fn transpose(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    (0..cols)
        .flat_map(|j| (0..rows).map(move |i| (i, j)))
        .map(|(i, j)| g.at(i, j))
        .collect()
}

/// Returns the ZP form of the ZC matrix `a`, which is `rows × cols` with `cols` even.
///
/// A ZC matrix is a complex matrix with the real and imaginary part of each element side
/// by side, in two columns. In the ZP form the real parts of every row go to the top
/// `rows` rows and the imaginary parts to the `rows` rows below, so the result is
/// `2·rows × cols/2` (Py,x with a descriptor, Owner's Handbook p. 163). An odd `cols`
/// ignores its last column.
pub fn zc_to_zp(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let n = cols / 2;
    let part =
        |offset: usize| (0..rows).flat_map(move |i| (0..n).map(move |j| g.at(i, 2 * j + offset)));
    part(0).chain(part(1)).collect()
}

/// Returns the ZC form of the ZP matrix `a`, which is `rows × cols` with `rows` even.
///
/// This is the inverse of [`zc_to_zp`], and gives `rows/2 × 2·cols` (Cy,x with a
/// descriptor, p. 163). An odd `rows` ignores its last row.
pub fn zp_to_zc(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let m = rows / 2;
    (0..m)
        .flat_map(|i| (0..cols).flat_map(move |j| [g.at(i, j), g.at(m + i, j)]))
        .collect()
}

/// Returns the Z̃ form `[[X, −Y], [Y, X]]` of the ZP matrix `a`, which is `rows × cols`
/// with `rows` even.
///
/// `X` is the top half of `a` and `Y` the bottom half. The result is `rows × 2·cols`
/// (MATRIX 2, p. 164). An odd `rows` ignores its last row.
pub fn zp_to_tilde(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    let m = rows / 2;
    let row = |i: usize| {
        // Row `i` of the top half is `x, −y` and of the bottom half `y, x`, where
        // x and y are rows `i` and `m + i` of `a`.
        let (x, y) = (i, m + i);
        (0..cols)
            .map(move |j| g.at(x, j))
            .chain((0..cols).map(move |j| -g.at(y, j)))
    };
    let below = |i: usize| {
        let (x, y) = (i, m + i);
        (0..cols)
            .map(move |j| g.at(y, j))
            .chain((0..cols).map(move |j| g.at(x, j)))
    };
    (0..m).flat_map(row).chain((0..m).flat_map(below)).collect()
}

/// Returns the ZP form of the Z̃ matrix `a`, which is `rows × cols` with `cols` even: its
/// left `cols/2` columns.
///
/// This is the inverse of [`zp_to_tilde`] (MATRIX 3, p. 164). An odd `cols` rounds the
/// half down.
pub fn tilde_to_zp(a: &[Real], rows: usize, cols: usize) -> Vec<Real> {
    let g = Grid { data: a, cols };
    (0..rows)
        .flat_map(|i| (0..cols / 2).map(move |j| g.at(i, j)))
        .collect()
}

/// Returns the row norm of the `rows × cols` matrix `a`: the largest sum of the absolute
/// values of one row.
///
/// This is the calculator's MATRIX 7. Each row is summed in 13 digits from the first
/// column on and rounded once.
pub fn row_norm(a: &[Real], rows: usize, cols: usize) -> Arith {
    let g = Grid { data: a, cols };
    let mut norm = Arith::exact(Real::ZERO);
    for i in 0..rows {
        let sum = (0..cols).fold(Wide::ZERO, |s, j| s.add13(Wide::from(g.at(i, j).abs())));
        let row = sum.to_real();
        if row.value > norm.value {
            norm = row;
        }
    }
    norm
}

/// Returns the Frobenius norm of `a`: the square root of the sum of the squares of its
/// elements.
///
/// This is the calculator's MATRIX 8. Each square is truncated to 13 digits and they are
/// added in row-major order in 13 digits. The root of that sum is exact and rounded once.
/// An element whose square is outside the range of a `Real` still counts.
pub fn frobenius_norm(a: &[Real]) -> Arith {
    let sum = a.iter().fold(Wide::ZERO, |s, &x| {
        s.add13(Wide::from(x).mul13(Wide::from(x)))
    });
    sum.sqrt10()
}

/// Returns what replaces a zero pivot in an LU decomposition.
///
/// `column_max` is the element of largest absolute value in that column of the matrix as
/// it was before the decomposition started. The replacement is `10^-10` times the power
/// of ten of that element, so `10^(e − 10)` for an element with decimal exponent `e`, or
/// `1E-99` if the element is 0 or the result is below `1E-99`. A pivot is therefore never
/// zero, and a singular matrix still decomposes (Advanced Functions Handbook pp. 99 and
/// 100: the determinant is 0 only by underflow).
pub fn zero_pivot_replacement(column_max: Real) -> Real {
    // Measured on an original HP-15C (2026-12-09): the 2 × 2 matrix of 2s has the
    // determinant 2E-10 (a pivot of 1E-10) and the matrix of 50s has 5E-8 (a pivot of
    // 1E-9). All the elements were equal there, so that the element that sets the power
    // of ten is the one of largest magnitude in the column is *unverified*.
    let exponent = i32::from(column_max.abs().exponent()) - 10;
    if column_max.is_zero() || exponent < -99 {
        Real::from_scaled(false, 1, -99)
    } else {
        Real::from_scaled(false, 1, exponent)
    }
}

/// An LU decomposition: the elements in the stored form and the pivot record.
///
/// Make one with [`lu_decompose`]. [`determinant`], [`solve`] and [`scaled_inverse`] take
/// its two fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lu {
    /// The `n × n` elements, row by row.
    ///
    /// U is on and above the diagonal and the multipliers of L are below it, in the order
    /// of the rows after the interchanges (Advanced Functions Handbook p. 83).
    pub elements: Vec<Real>,
    /// The pivot record, one entry per column.
    ///
    /// Entry `j` is the row, from `j` to `n − 1`, that was chosen as pivot and exchanged
    /// with row `j` when column `j` was reduced.
    pub pivots: Vec<usize>,
}

/// Decomposes the `n × n` matrix `a` into L and U by Doolittle's method with partial
/// pivoting.
///
/// Column by column, each element (above and below the diagonal alike) is `a` minus the
/// 13-digit sum of the products of the stored elements to its left and above it (as in
/// [`residual`], with the inner index increasing), rounded to 10 digits. The pivot is the
/// rounded candidate of largest magnitude from the diagonal down, the topmost row (the
/// smallest index) on a tie, and the rows are exchanged. Each multiplier of L is the
/// stored 10-digit candidate divided by the pivot, rounded once. A zero pivot is replaced
/// by [`zero_pivot_replacement`], and the multipliers are divided by the replacement.
///
/// This does not fail: a singular matrix decomposes with a tiny pivot.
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
    let mut flag = OverflowFlag::new();
    let at = |w: &[Real], r: usize, c: usize| w.get(r * n + c).copied().or_invariant(Real::ZERO);
    for j in 0..n {
        // The elements of U above the diagonal, then the candidate pivots from the
        // diagonal down: both are `a` minus the products of the columns to the left.
        for i in 0..n {
            let sum = subtract_dot(
                at(&w, i, j),
                (0..i.min(j)).map(|k| (at(&w, i, k), at(&w, k, j))),
            );
            let rounded = flag.take(sum.to_real());
            if let Some(e) = w.get_mut(i * n + j) {
                *e = rounded;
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
            if let Ok(q) = Wide::from(at(&w, i, j)).divide10(pivot)
                && let Some(e) = w.get_mut(i * n + j)
            {
                *e = flag.take(q);
            }
        }
    }
    flag.finish(Lu {
        elements: w,
        pivots,
    })
}

/// Returns the determinant of the matrix whose LU decomposition is `lu` with the pivot
/// record `pivots`.
///
/// The determinant is the product of the diagonal, negated for each column `j` (the last
/// included) whose entry `pivots[j]` is not `j`. The product starts from 1 and is
/// multiplied by the diagonal elements in order, each partial product truncated to 13
/// digits. It is rounded once, so partial products outside the range of a `Real` do not
/// overflow or underflow while the final value is in range.
pub fn determinant(lu: &[Real], pivots: &[usize], n: usize) -> Arith {
    let g = Grid { data: lu, cols: n };
    let negative = pivots.iter().enumerate().filter(|&(j, &p)| p != j).count() % 2 == 1;
    let product = (0..n).fold(Wide::ONE, |d, j| d.mul13(Wide::from(g.at(j, j))));
    let signed = if negative { product.negated() } else { product };
    signed.to_real()
}

/// Returns the solution `X` of `A·X = B` for the `n × cols` matrix `X`.
///
/// `A` is given by its LU decomposition `lu` and pivot record `pivots`, and `b` is
/// `n × cols`.
///
/// `b` is permuted by the row exchanges of every column but the last: rows `j` and
/// `pivots[j]` for `j` from 0 to `n − 2`, in order. The last entry of `pivots` is
/// ignored. Then, for each column:
///
/// 1. Forward substitution (L has a unit diagonal): `y_i` is `b_i` minus the 13-digit sum
///    of `l_ik·y_k` for `k < i`, rounded to 10 digits.
/// 2. Back substitution: `x_i` is `y_i` minus the 13-digit sum of `u_ik·x_k` for `k > i`
///    in increasing order, divided by `u_ii` and rounded once. The numerator is not
///    rounded first.
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] (Error 0) if a diagonal element of U is zero. A
/// decomposition made by [`lu_decompose`] has none, but a 0 written to a diagonal element
/// of a matrix in LU form can.
pub fn solve(
    lu: &[Real],
    pivots: &[usize],
    n: usize,
    b: &[Real],
    cols: usize,
) -> Result<Arith<Vec<Real>>, Error> {
    // That the last entry of `pivots` is ignored is the behavior of the original HP-15C
    // firmware, run in a microcode simulator (2026-12-13).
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
    let mut flag = OverflowFlag::new();
    let at = |x: &[Real], r: usize, c: usize| x.get(r * cols + c).copied().or_invariant(Real::ZERO);
    for c in 0..cols {
        for i in 0..n {
            let r = flag.take(
                subtract_dot(at(&x, i, c), (0..i).map(|k| (l.at(i, k), at(&x, k, c)))).to_real(),
            );
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = r;
            }
        }
        for i in (0..n).rev() {
            let numerator =
                subtract_dot(at(&x, i, c), (i + 1..n).map(|k| (l.at(i, k), at(&x, k, c))));
            let q = flag.take(numerator.divide10(l.at(i, i))?);
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = q;
            }
        }
    }
    Ok(flag.finish(x))
}

/// Returns `scale · A⁻¹` for the matrix `A` given by its LU decomposition and pivot
/// record. With `scale = 1` the result is the inverse itself.
///
/// The result is not computed by solving with the identity. It is formed from U⁻¹ and L⁻¹
/// with rounded 10-digit entries, which are multiplied:
///
/// 1. U⁻¹, column `j` from the diagonal up: the entry `(i, j)` is `e_ij` minus the
///    13-digit sum of `u_ik·iu_kj` for `k` from `i + 1` to `j`, divided by `u_ii` and
///    rounded (`e_ij` is 1 on the diagonal and 0 above it).
/// 2. L⁻¹, unit diagonal, column `j` from the diagonal down: the entry is `e_ij` minus
///    the 13-digit sum of `l_ik·il_kj` for `k` from `i − 1` down to `j`, rounded.
/// 3. Element `(i, j)` of the product is the 13-digit sum of `iu_ik·il_kj` for `k` from
///    `max(i, j + 1)` to `n − 1`, then `iu_ij` added last (the term of the unit diagonal
///    of L⁻¹), rounded once.
/// 4. Columns `k` and `pivots[k]` are exchanged for `k` from `n − 2` down to 0.
///
/// A `scale` other than 1 multiplies each element of that result (one product rounded
/// once).
///
/// # Errors
///
/// Returns [`Error::ImproperMath`] (Error 0) if a diagonal element of U is zero, as
/// [`solve`] does.
///
/// # Panics
///
/// Panics in a debug build if `pivots` has fewer than `n − 1` entries. A release build
/// does not panic and treats the missing entries as no exchange.
pub fn scaled_inverse(
    lu: &[Real],
    pivots: &[usize],
    n: usize,
    scale: Real,
) -> Result<Arith<Vec<Real>>, Error> {
    let g = Grid { data: lu, cols: n };
    let mut flag = OverflowFlag::new();
    let mut iu = vec![Real::ZERO; n * n];
    for j in 0..n {
        for i in (0..=j).rev() {
            let e = if i == j { Real::ONE } else { Real::ZERO };
            let numerator = subtract_dot(
                e,
                (i + 1..=j).map(|k| {
                    (
                        g.at(i, k),
                        iu.get(k * n + j).copied().or_invariant(Real::ZERO),
                    )
                }),
            );
            let q = flag.take(numerator.divide10(g.at(i, i))?);
            if let Some(slot) = iu.get_mut(i * n + j) {
                *slot = q;
            }
        }
    }
    let mut il = vec![Real::ZERO; n * n];
    for j in 0..n {
        for i in j..n {
            let e = if i == j { Real::ONE } else { Real::ZERO };
            let r = flag.take(
                subtract_dot(
                    e,
                    (j..i).rev().map(|k| {
                        (
                            g.at(i, k),
                            il.get(k * n + j).copied().or_invariant(Real::ZERO),
                        )
                    }),
                )
                .to_real(),
            );
            if let Some(slot) = il.get_mut(i * n + j) {
                *slot = r;
            }
        }
    }
    let (giu, gil) = (Grid { data: &iu, cols: n }, Grid { data: &il, cols: n });
    let mut inverse = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let sum = dot13((i.max(j + 1)..n).map(|k| (giu.at(i, k), gil.at(k, j))));
            let r = flag.take(sum.add13(Wide::from(giu.at(i, j))).to_real());
            inverse.push(r);
        }
    }
    for k in (0..n.saturating_sub(1)).rev() {
        let p = pivots.get(k).copied().or_invariant(k);
        if p != k && p < n {
            for row in 0..n {
                inverse.swap(row * n + k, row * n + p);
            }
        }
    }
    if scale != Real::ONE {
        for e in &mut inverse {
            *e = flag.take(e.times(scale));
        }
    }
    Ok(flag.finish(inverse))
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
    fn frobenius_norm_of_elements_whose_squares_overflow() {
        // 64 elements of 1E60: the squares are 1E120, outside the range of a Real, but
        // the norm is 8E60.
        let a = vec![e(1, 60); 64];
        assert_eq!(frobenius_norm(&a), Arith::exact(e(8, 60)));
        assert_eq!(frobenius_norm(&rs(&[3.0, 4.0])), Arith::exact(e(5, 0)));
        assert_eq!(frobenius_norm(&[]), Arith::exact(Real::ZERO));
        // A tiny norm: 3E-60 and 4E-60 give 5E-60.
        assert_eq!(
            frobenius_norm(&[e(3, -60), e(4, -60)]),
            Arith::exact(e(5, -60))
        );
    }

    #[test]
    fn row_norm_is_the_largest_row_sum() {
        let a = rs(&[1.0, -2.0, 3.0, -4.0, 0.5, 0.25]);
        assert_eq!(row_norm(&a, 2, 3), Arith::exact(r(6.0)));
        assert_eq!(row_norm(&a, 3, 2), Arith::exact(r(7.0)));
        assert_eq!(row_norm(&[], 0, 0), Arith::exact(Real::ZERO));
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
    fn residual_subtracts_the_whole_sum() {
        // The products are summed first and the sum is subtracted from r. Subtracting one
        // product at a time, or exactly, gives -7.483405627E1; the firmware gives ...628.
        let out = residual(
            &rs(&[-95.00103559]),
            &rs(&[0.9385259236, 0.7245581622]),
            1,
            2,
            &rs(&[-0.6693950863, -26.96641304]),
            1,
        );
        assert_eq!(out.value[0].to_string(), "-7.483405628E1");
        // 1.000000002 - 1.000000001² = -1E-18 exactly, but the 13-digit product is
        // 1.000000002000 and the residual is 0.
        let a = [e(1_000_000_001, -9)];
        let r = [e(1_000_000_002, -9)];
        assert_eq!(residual(&r, &a, 1, 1, &a, 1).value, [Real::ZERO]);
    }

    #[test]
    fn a_term_14_places_below_the_sum_is_dropped() {
        // 2.5 × 4.000000002 = 10.000000005 (11 digits). A second term of -9E-13 has its
        // leading digit 14 places below the 1 of 10, so it is ignored and the sum rounds
        // up to 1.000000001E1; -9E-12 is 13 places below and counts, giving 1.000000000E1.
        let y = |small: f64| rs(&[2.5, small]);
        let x = rs(&[4.000_000_002, 1.0]);
        let product = |small: f64| multiply(&y(small), 1, 2, &x, 1).value[0].to_string();
        assert_eq!(product(-9e-13), "1.000000001E1");
        assert_eq!(product(-9e-12), "1.000000000E1");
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
        assert_eq!(zero_pivot_replacement(-e(5, 0)), e(1, -10));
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
        assert_eq!(
            determinant(&lu.elements, &lu.pivots, 3),
            Arith::exact(e(1, 60))
        );
        // The same with the small factor first: no underflow on the way.
        let a = diag([e(1, -60), e(1, 60), e(1, 60)]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(
            determinant(&lu.elements, &lu.pivots, 3),
            Arith::exact(e(1, 60))
        );
        // A result out of range still overflows or underflows.
        let a = diag([e(1, 60), e(1, 60), e(1, 60)]);
        let lu = lu_decompose(&a, 3).value;
        assert!(determinant(&lu.elements, &lu.pivots, 3).overflow);
        let a = diag([e(1, -60), e(1, -60), e(1, -60)]);
        let lu = lu_decompose(&a, 3).value;
        assert_eq!(
            determinant(&lu.elements, &lu.pivots, 3),
            Arith::exact(Real::ZERO)
        );
        // Signs: a negative pivot and an interchange.
        let lu = lu_decompose(&rs(&[0.0, 2.0, -3.0, 1.0]), 2).value;
        assert_eq!(determinant(&lu.elements, &lu.pivots, 2).value, r(6.0));
    }

    #[test]
    fn determinant_is_a_chain_of_13_digit_products() {
        // The exact product is 10000.000005, which would round to 1.000000001E4. The running
        // product is truncated to 13 digits at each step and the firmware gives 1.000000000E4.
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
            "1.000000000E4"
        );
        // The exact product of these four is 1464.889497; the chain gives ...496.
        let mut a = vec![Real::ZERO; 16];
        for (k, v) in [9.163364092, 6.588799772, 7.008075688, 3.462141618]
            .iter()
            .enumerate()
        {
            a[k * 5] = r(*v);
        }
        let lu = lu_decompose(&a, 4).value;
        assert_eq!(
            determinant(&lu.elements, &lu.pivots, 4).value.to_string(),
            "1.464889496E3"
        );
    }

    #[test]
    fn multipliers_divide_the_stored_candidate() {
        // The candidate L[2][1] is stored as -2.875719900E0 before the division by the pivot
        // -5.004581392E-1, not divided as the 13-digit sum.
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
        let shown: Vec<String> = lu.elements.iter().map(|v| v.to_string()).collect();
        assert_eq!(
            shown,
            [
                "-1.818323236E-1",
                "1.192092916E-1",
                "2.408425046E-1",
                "6.793722038E-1",
                "-2.875719900E0",
                "-2.868441186E0",
                "-7.721888085E-1",
                "-5.004581392E-1",
                "-1.078104105E0",
            ]
        );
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

    #[test]
    fn the_inverse_is_u_inverse_times_l_inverse() {
        // Solving with the identity gives 2.451823201E-3 at (1, 2) and 1.960551711E-2 at
        // (1, 3); the firmware builds the rounded U⁻¹ and L⁻¹ and multiplies them.
        let a = rs(&[
            -0.8909541902,
            2.044490827,
            82.31342323,
            -94.4,
            38.9252615,
            6.725345967,
            62.82177191,
            -4.891459347,
            -1.789248331,
        ]);
        let lu = lu_decompose(&a, 3).value;
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 3, e(1, 0))
            .unwrap()
            .value;
        let shown: Vec<String> = inv.iter().map(|v| v.to_string()).collect();
        assert_eq!(
            shown,
            [
                "2.258414093E-4",
                "2.451823198E-3",
                "1.960551712E-2",
                "-1.558408404E-3",
                "3.176806593E-2",
                "4.771461967E-2",
                "1.218983887E-2",
                "-7.625130240E-4",
                "-9.729213231E-4",
            ]
        );
    }

    fn shown(x: &[Real]) -> Vec<String> {
        x.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn a_dot_product_adds_in_increasing_inner_index() {
        // Added from the last term it gives -9.422202103E1.
        let y = rs(&[14.70537144, 32.75869209, 0.003137194231]);
        let x = rs(&[-6.399657171, -0.009324186845, 61.44437190]);
        let out = multiply(&y, 1, 3, &x, 1).value;
        assert_eq!(out[0].to_string(), "-9.422202102E1");
    }

    #[test]
    fn the_row_norm_adds_each_row_from_the_first_column_in_13_digits() {
        let a = rs(&[4.183542057, -1.791571112e-6, -3.657592895e-5]);
        assert_eq!(row_norm(&a, 1, 3).value.to_string(), "4.183580424E0");
    }

    #[test]
    fn the_frobenius_norm_adds_truncated_squares_in_row_major_order() {
        // Exact squares give 8.531408161E2.
        let a = rs(&[-853.0908553, -0.5641842938, 9.215409577, -0.05036365034]);
        assert_eq!(frobenius_norm(&a).value.to_string(), "8.531408160E2");
    }

    #[test]
    fn the_inverse_adds_the_diagonal_term_last() {
        // Starting the sum with the U⁻¹ term changes some elements.
        let a = rs(&[
            6.922086950,
            -4.501,
            0.2507321336,
            -50.77517141,
            -0.912,
            -7.800444661,
            -46.95737104,
            -0.9,
            -0.52,
        ]);
        let lu = lu_decompose(&a, 3).value;
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 3, e(1, 0))
            .unwrap()
            .value;
        assert_eq!(
            shown(&inv),
            [
                "4.157832507E-3",
                "1.629923768E-3",
                "-2.244543843E-2",
                "-2.158801564E-1",
                "-5.191914919E-3",
                "-2.620932170E-2",
                "-1.824505675E-3",
                "-1.382004077E-1",
                "1.491676354E-1",
            ]
        );
    }

    #[test]
    fn l_inverse_terms_are_added_in_decreasing_k() {
        let a = rs(&[
            -81.47734021,
            -0.7898,
            83.62676794,
            26.34624560,
            80.96017807,
            -9.282197525,
            15.68673433,
            0.4522948869,
            -71.46759659,
            0.1799099094,
            -0.659,
            88.18630854,
            -7.002003326,
            -0.6446,
            0.5142057194,
            7.402466493,
        ]);
        let lu = lu_decompose(&a, 4).value;
        let inv = scaled_inverse(&lu.elements, &lu.pivots, 4, e(1, 0))
            .unwrap()
            .value;
        assert_eq!(
            shown(&inv),
            [
                "-9.157377558E-4",
                "9.913232066E-3",
                "1.183390821E-2",
                "-1.383249940E-1",
                "1.122164558E-2",
                "-9.010418647E-3",
                "1.144962260E-1",
                "-1.403393367E0",
                "1.138588514E-2",
                "7.019993581E-3",
                "6.076461752E-3",
                "-1.133421090E-1",
                "-6.799373360E-4",
                "8.104683387E-3",
                "2.074184068E-2",
                "-1.100846958E-1",
            ]
        );
    }

    fn parse(text: &str) -> Real {
        text.parse().unwrap()
    }

    fn ints(values: &[u8]) -> Vec<Real> {
        values.iter().map(|&v| Real::from(v)).collect()
    }

    #[test]
    fn multiply_keeps_13_digits_through_cancellation() {
        // The row (10¹⁰, 1, −10¹⁰) times a column of ones. The partial sums keep 13 digits,
        // so the 1 survives the cancellation of the two large terms.
        let row = [parse("1e10"), Real::ONE, parse("-1e10")];
        let ones = [Real::ONE; 3];
        let product = multiply(&row, 1, 3, &ones, 1);
        assert_eq!(product.value, [Real::ONE]);
    }

    #[test]
    fn multiply_of_two_square_matrices_is_row_by_column() {
        let product = multiply(&ints(&[1, 2, 3, 4]), 2, 2, &ints(&[5, 6, 7, 8]), 2);
        assert_eq!(product.value, ints(&[19, 22, 43, 50]));
    }

    #[test]
    fn transpose_multiply_uses_the_transpose_of_the_first_matrix() {
        // aᵀ is [[1, 3], [2, 4]].
        let product = transpose_multiply(&ints(&[1, 2, 3, 4]), 2, 2, &ints(&[5, 6, 7, 8]), 2);
        assert_eq!(product.value, ints(&[26, 30, 38, 44]));
    }

    #[test]
    fn the_residual_of_a_rounded_inverse_shows_its_error() {
        // 0.3333333333 is the best 10-digit approximation of the inverse of 3.
        // The residual shows how far 3 × 0.3333333333 is from 1.
        let inverse = parse("0.3333333333");
        let r = residual(&[Real::ONE], &[Real::from(3_u8)], 1, 1, &[inverse], 1);
        assert_eq!(r.value, [parse("1e-10")]);
    }

    #[test]
    fn transpose_turns_rows_into_columns() {
        // [[1, 2, 3], [4, 5, 6]] becomes [[1, 4], [2, 5], [3, 6]].
        let a = ints(&[1, 2, 3, 4, 5, 6]);
        assert_eq!(transpose(&a, 2, 3), ints(&[1, 4, 2, 5, 3, 6]));
    }

    #[test]
    fn zc_puts_real_parts_on_top_of_imaginary_parts_in_zp() {
        // One row with the elements 1 + 2i and 3 + 4i.
        let zc = ints(&[1, 2, 3, 4]);
        // The real parts (1, 3) on top, the imaginary parts (2, 4) below.
        assert_eq!(zc_to_zp(&zc, 1, 4), ints(&[1, 3, 2, 4]));
    }

    #[test]
    fn zp_to_zc_is_the_inverse_of_zc_to_zp() {
        assert_eq!(zp_to_zc(&ints(&[1, 3, 2, 4]), 2, 2), ints(&[1, 2, 3, 4]));
    }

    #[test]
    fn the_tilde_form_is_x_minus_y_over_y_x() {
        // X = [[1, 3]] and Y = [[2, 4]].
        let zp = ints(&[1, 3, 2, 4]);
        let tilde = zp_to_tilde(&zp, 2, 2);
        // [[1, 3, −2, −4], [2, 4, 1, 3]]
        let n = |v: u8| Real::from(v);
        let expected = [n(1), n(3), -n(2), -n(4), n(2), n(4), n(1), n(3)];
        assert_eq!(tilde, expected);
    }

    #[test]
    fn the_zp_form_is_the_left_half_of_the_tilde_form() {
        let zp = ints(&[1, 3, 2, 4]);
        let tilde = zp_to_tilde(&zp, 2, 2);
        assert_eq!(tilde_to_zp(&tilde, 2, 4), zp);
    }

    #[test]
    fn the_row_norm_uses_absolute_values() {
        // The rows are (1, −2) and (3, 4).
        let a = ints(&[1, 2, 3, 4]);
        let a = [a[0], -a[1], a[2], a[3]];
        assert_eq!(row_norm(&a, 2, 2).value, Real::from(7_u8));
    }

    #[test]
    fn the_frobenius_norm_of_squares_above_the_range_is_in_range() {
        // The squares are 10¹²⁰, far above the range, but the norm is not.
        let big = parse("1e60");
        let norm = frobenius_norm(&[big, big]);
        assert!(!norm.overflow);
        assert_eq!(norm.value.to_string(), "1.414213562E60");
    }

    #[test]
    fn the_zero_pivot_replacement_depends_only_on_the_power_of_ten() {
        assert_eq!(zero_pivot_replacement(Real::from(2_u8)), parse("1e-10"));
        // Only the power of ten counts: 50 and 99 both give 10⁻⁹.
        assert_eq!(zero_pivot_replacement(Real::from(50_u8)), parse("1e-9"));
        assert_eq!(zero_pivot_replacement(Real::from(99_u8)), parse("1e-9"));
        assert_eq!(zero_pivot_replacement(Real::ZERO), parse("1e-99"));
    }

    #[test]
    fn a_stored_multiplier_makes_the_determinant_off_in_the_last_digit() {
        // The matrix [[4, 3], [6, 3]] has the determinant −6.
        let lu = lu_decompose(&ints(&[4, 3, 6, 3]), 2).value;
        // The larger candidate pivot, 6, comes from row 1.
        assert_eq!(lu.pivots, [1, 1]);
        assert_eq!(lu.elements[0], Real::from(6_u8));
        // The multiplier 4/6 is stored with 10 digits, so the determinant is off in the last one.
        let det = determinant(&lu.elements, &lu.pivots, 2);
        assert_eq!(det.value.to_string(), "-5.999999999E0");
    }

    #[test]
    fn the_determinant_of_a_singular_matrix_is_not_zero() {
        // The zero pivot is replaced, so the determinant is 2×10⁻¹⁰ and not 0.
        let lu = lu_decompose(&ints(&[2, 2, 2, 2]), 2).value;
        let det = determinant(&lu.elements, &lu.pivots, 2);
        assert_eq!(det.value, parse("2e-10"));
    }

    #[test]
    fn solve_gives_the_exact_solution_of_a_two_by_two_system() {
        // 2x + y = 3 and x + 3y = 5.
        let lu = lu_decompose(&ints(&[2, 1, 1, 3]), 2).value;
        let x = solve(&lu.elements, &lu.pivots, 2, &ints(&[3, 5]), 1).unwrap();
        assert_eq!(x.value, [parse("0.8"), parse("1.4")]);
    }

    #[test]
    fn the_inverse_is_multiplied_by_the_scale() {
        let lu = lu_decompose(&ints(&[2, 1, 1, 3]), 2).value;
        let inverse = scaled_inverse(&lu.elements, &lu.pivots, 2, Real::ONE).unwrap();
        let expected = ["0.6", "-0.2", "-0.2", "0.4"].map(parse);
        assert_eq!(inverse.value, expected);
        // With a scale, each element is multiplied: 5·A⁻¹.
        let scaled = scaled_inverse(&lu.elements, &lu.pivots, 2, Real::from(5_u8)).unwrap();
        let expected = ["3", "-1", "-1", "2"].map(parse);
        assert_eq!(scaled.value, expected);
    }
}
