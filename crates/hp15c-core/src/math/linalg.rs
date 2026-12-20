//! Linear algebra on row-major slices of [`Real`]: products, residual, norms, LU
//! decomposition, determinant, solving, inverse and the rearrangements of complex
//! matrices.
//!
//! Use these functions to get the matrix results of the HP-15C, digit for digit, without
//! a [`Calculator`](crate::Calculator). Start with [`multiply`], or with [`lu_decompose`]
//! followed by [`determinant`], [`solve`] or [`scaled_inverse`].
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
//! correct an inverse. [`Accumulator`] is an exact sum that no matrix operation uses.
//!
//! # Range
//!
//! An overflow of a final element clamps it to `±9.999999999E99` and is reported in
//! [`Arith::overflow`], like any other function. A result below `1E-99` becomes 0. The
//! 13-digit intermediate values are not range-checked.
//!
//! # Examples
//!
//! ```
//! use hp15c_core::math::linalg::multiply;
//! use hp15c_core::Real;
//!
//! // The row (10¹⁰, 1, −10¹⁰) times a column of ones. The partial sums keep 13 digits,
//! // so the 1 survives the cancellation of the two large terms.
//! let row: [Real; 3] = ["1e10".parse()?, Real::ONE, "-1e10".parse()?];
//! let ones = [Real::ONE; 3];
//! let product = multiply(&row, 1, 3, &ones, 1);
//! assert_eq!(product.value, [Real::ONE]);
//! # Ok::<(), hp15c_core::ParseRealError>(())
//! ```

// The arithmetic is the firmware's, found by running the HP-15C ROM in a simulator
// (2026-12-14). Its steps are in `wide.rs`: `mul13` (a product truncated to 13 digits),
// `add13` (the 13-digit sum with the drop rule) and `round10` (the final rounding to 10
// digits, with the overflow clamp and the underflow to 0). The functions below name
// those steps in their bodies.

use crate::error::Error;
use crate::invariant::Invariant;
use crate::number::{Arith, Real};

use super::wide::{Wide, add13, divide10, exact, isqrt, mul13, pow10, round10, sqrt10};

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
    /// Creates a sum of zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::math::linalg::Accumulator;
    /// use hp15c_core::Real;
    ///
    /// assert_eq!(Accumulator::new().round().value, Real::ZERO);
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::math::linalg::Accumulator;
    /// use hp15c_core::Real;
    ///
    /// // The sum 1E20 + 1 needs 21 digits, and none of them is lost.
    /// let mut sum = Accumulator::new();
    /// sum.add_real("1e20".parse()?);
    /// sum.add_real(Real::ONE);
    /// sum.sub_real("1e20".parse()?);
    /// assert_eq!(sum.round().value, Real::ONE);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::math::linalg::Accumulator;
    /// use hp15c_core::Real;
    ///
    /// // 1E60·1E60 + 1E60·1E60 is above the range.
    /// let big: Real = "1e60".parse()?;
    /// let mut sum = Accumulator::new();
    /// sum.add_product(big, big);
    /// sum.add_product(big, big);
    /// let rounded = sum.round();
    /// assert!(rounded.overflow);
    /// assert_eq!(rounded.value, "9.999999999e99".parse()?);
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
    pub fn round(&self) -> Arith {
        match self.leading() {
            Some((negative, n, exp10)) => Real::from_wide(negative, n, exp10),
            None => exact(Real::ZERO),
        }
    }

    /// Returns the sum divided by `divisor`, rounded once to 10 digits.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMath`] (Error 0) if `divisor` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::math::linalg::Accumulator;
    /// use hp15c_core::{Error, Real};
    ///
    /// // (1E20 + 1 − 1E20) / 3
    /// let mut sum = Accumulator::new();
    /// sum.add_real("1e20".parse()?);
    /// sum.add_real(Real::ONE);
    /// sum.sub_real("1e20".parse()?);
    /// let third = sum.divided_by(Real::from(3_u8))?;
    /// assert_eq!(third.value.to_string(), "3.333333333E-1");
    /// assert_eq!(sum.divided_by(Real::ZERO), Err(Error::ImproperMath));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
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

    /// Returns the square root of the sum, rounded once to 10 digits.
    ///
    /// A negative sum gives 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::math::linalg::Accumulator;
    /// use hp15c_core::Real;
    ///
    /// // The length of (1E60, 1E60) needs squares that are out of the range of a `Real`.
    /// let big: Real = "1e60".parse()?;
    /// let mut sum = Accumulator::new();
    /// sum.add_product(big, big);
    /// sum.add_product(big, big);
    /// let length = sum.sqrt();
    /// assert!(!length.overflow);
    /// assert_eq!(length.value.to_string(), "1.414213562E60");
    /// # Ok::<(), hp15c_core::ParseRealError>(())
    /// ```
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

/// Returns the running 13-digit sum of the products of `pairs`, added in order from zero.
fn dot13(pairs: impl IntoIterator<Item = (Real, Real)>) -> Wide {
    pairs.into_iter().fold(Wide::ZERO, |sum, (a, b)| {
        add13(sum, mul13(Wide::from(a), Wide::from(b)))
    })
}

/// Returns `start` minus the sum of the products of `pairs`: the products are summed
/// first (`dot13`), then the sum is subtracted from `start`.
fn subtract_dot(start: Real, pairs: impl IntoIterator<Item = (Real, Real)>) -> Wide {
    add13(Wide::from(start), dot13(pairs).negated())
}

/// Collects the values and the overflow flag of the elements computed together.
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

/// Returns the product `a·b` of the `rows × inner` matrix `a` and the `inner × cols`
/// matrix `b`.
///
/// The result has `rows × cols` elements, row by row. Each element is the 13-digit sum of
/// its products in order of increasing inner index, rounded once to 10 digits.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::multiply;
/// use hp15c_core::Real;
///
/// let a = [1_u8, 2, 3, 4].map(Real::from);
/// let b = [5_u8, 6, 7, 8].map(Real::from);
/// let product = multiply(&a, 2, 2, &b, 2);
/// assert_eq!(product.value, [19_u8, 22, 43, 50].map(Real::from));
/// ```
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
            out.push(round10(dot13(
                (0..inner).map(|k| (ga.at(i, k), gb.at(k, j))),
            )));
        }
    }
    collect(out)
}

/// Returns the product `aᵀ·b` of the transpose of the `inner × rows` matrix `a` and the
/// `inner × cols` matrix `b`.
///
/// The result is `rows × cols`. It is the calculator's MATRIX 5. The sums are those of
/// [`multiply`].
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::transpose_multiply;
/// use hp15c_core::Real;
///
/// let a = [1_u8, 2, 3, 4].map(Real::from);
/// let b = [5_u8, 6, 7, 8].map(Real::from);
/// // aᵀ is [[1, 3], [2, 4]].
/// let product = transpose_multiply(&a, 2, 2, &b, 2);
/// assert_eq!(product.value, [26_u8, 30, 38, 44].map(Real::from));
/// ```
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
            out.push(round10(dot13(
                (0..inner).map(|k| (ga.at(k, i), gb.at(k, j))),
            )));
        }
    }
    collect(out)
}

/// Returns the residual `r − a·b`, which is the calculator's MATRIX 6.
///
/// `r` is `rows × cols`, `a` is `rows × inner` and `b` is `inner × cols`. Each element is
/// the 13-digit sum of the products as in [`multiply`], subtracted from the element of
/// `r` in 13 digits and rounded once. The sum is not rounded before the subtraction,
/// which is what makes the residual of an inverse useful.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::residual;
/// use hp15c_core::Real;
///
/// // 0.3333333333 is the best 10-digit approximation of the inverse of 3.
/// // The residual shows how far 3 × 0.3333333333 is from 1.
/// let inverse: Real = "0.3333333333".parse()?;
/// let r = residual(&[Real::ONE], &[Real::from(3_u8)], 1, 1, &[inverse], 1);
/// assert_eq!(r.value, ["1e-10".parse()?]);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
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
            out.push(round10(subtract_dot(
                gr.at(i, j),
                (0..inner).map(|k| (ga.at(i, k), gb.at(k, j))),
            )));
        }
    }
    collect(out)
}

/// Returns the transpose of the `rows × cols` matrix `a`, which is `cols × rows`.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::transpose;
/// use hp15c_core::Real;
///
/// let a = [1_u8, 2, 3, 4, 5, 6].map(Real::from);
/// // [[1, 2, 3], [4, 5, 6]] becomes [[1, 4], [2, 5], [3, 6]].
/// assert_eq!(transpose(&a, 2, 3), [1_u8, 4, 2, 5, 3, 6].map(Real::from));
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::zc_to_zp;
/// use hp15c_core::Real;
///
/// // One row with the elements 1 + 2i and 3 + 4i.
/// let zc = [1_u8, 2, 3, 4].map(Real::from);
/// // The real parts (1, 3) on top, the imaginary parts (2, 4) below.
/// assert_eq!(zc_to_zp(&zc, 1, 4), [1_u8, 3, 2, 4].map(Real::from));
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::zp_to_zc;
/// use hp15c_core::Real;
///
/// let zp = [1_u8, 3, 2, 4].map(Real::from);
/// assert_eq!(zp_to_zc(&zp, 2, 2), [1_u8, 2, 3, 4].map(Real::from));
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::zp_to_tilde;
/// use hp15c_core::Real;
///
/// // X = [[1, 3]] and Y = [[2, 4]].
/// let zp = [1_u8, 3, 2, 4].map(Real::from);
/// let tilde = zp_to_tilde(&zp, 2, 2);
/// // [[1, 3, −2, −4], [2, 4, 1, 3]]
/// let n = |v: u8| Real::from(v);
/// let expected = [n(1), n(3), -n(2), -n(4), n(2), n(4), n(1), n(3)];
/// assert_eq!(tilde, expected);
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::{tilde_to_zp, zp_to_tilde};
/// use hp15c_core::Real;
///
/// let zp = [1_u8, 3, 2, 4].map(Real::from);
/// let tilde = zp_to_tilde(&zp, 2, 2);
/// assert_eq!(tilde_to_zp(&tilde, 2, 4), zp);
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::row_norm;
/// use hp15c_core::Real;
///
/// // The rows are (1, −2) and (3, 4).
/// let a = [1_u8, 2, 3, 4].map(Real::from);
/// let a = [a[0], -a[1], a[2], a[3]];
/// assert_eq!(row_norm(&a, 2, 2).value, Real::from(7_u8));
/// ```
pub fn row_norm(a: &[Real], rows: usize, cols: usize) -> Arith {
    let g = Grid { data: a, cols };
    let mut norm = exact(Real::ZERO);
    for i in 0..rows {
        let sum = (0..cols).fold(Wide::ZERO, |s, j| add13(s, Wide::from(g.at(i, j).abs())));
        let row = round10(sum);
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::frobenius_norm;
/// use hp15c_core::Real;
///
/// // The squares are 10¹²⁰, far above the range, but the norm is not.
/// let big: Real = "1e60".parse()?;
/// let norm = frobenius_norm(&[big, big]);
/// assert!(!norm.overflow);
/// assert_eq!(norm.value.to_string(), "1.414213562E60");
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn frobenius_norm(a: &[Real]) -> Arith {
    let sum = a.iter().fold(Wide::ZERO, |s, &x| {
        add13(s, mul13(Wide::from(x), Wide::from(x)))
    });
    sqrt10(sum)
}

/// Returns what replaces a zero pivot in an LU decomposition.
///
/// `column_max` is the element of largest absolute value in that column of the matrix as
/// it was before the decomposition started. The replacement is `10^-10` times the power
/// of ten of that element, so `10^(e − 10)` for an element with decimal exponent `e`, or
/// `1E-99` if the element is 0 or the result is below `1E-99`. A pivot is therefore never
/// zero, and a singular matrix still decomposes (Advanced Functions Handbook pp. 99 and
/// 100: the determinant is 0 only by underflow).
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::zero_pivot_replacement;
/// use hp15c_core::Real;
///
/// assert_eq!(zero_pivot_replacement(Real::from(2_u8)), "1e-10".parse()?);
/// // Only the power of ten counts: 50 and 99 both give 10⁻⁹.
/// assert_eq!(zero_pivot_replacement(Real::from(50_u8)), "1e-9".parse()?);
/// assert_eq!(zero_pivot_replacement(Real::from(99_u8)), "1e-9".parse()?);
/// assert_eq!(zero_pivot_replacement(Real::ZERO), "1e-99".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::{determinant, lu_decompose};
/// use hp15c_core::Real;
///
/// // The matrix [[4, 3], [6, 3]] has the determinant −6.
/// let a = [4_u8, 3, 6, 3].map(Real::from);
/// let lu = lu_decompose(&a, 2).value;
/// // The larger candidate pivot, 6, comes from row 1.
/// assert_eq!(lu.pivots, [1, 1]);
/// assert_eq!(lu.elements[0], Real::from(6_u8));
/// // The multiplier 4/6 is stored with 10 digits, so the determinant is off in the last one.
/// let det = determinant(&lu.elements, &lu.pivots, 2);
/// assert_eq!(det.value.to_string(), "-5.999999999E0");
/// ```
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
    let at = |w: &[Real], r: usize, c: usize| w.get(r * n + c).copied().or_invariant(Real::ZERO);
    for j in 0..n {
        // The elements of U above the diagonal, then the candidate pivots from the
        // diagonal down: both are `a` minus the products of the columns to the left.
        for i in 0..n {
            let sum = subtract_dot(
                at(&w, i, j),
                (0..i.min(j)).map(|k| (at(&w, i, k), at(&w, k, j))),
            );
            let rounded = round10(sum);
            overflow |= rounded.overflow;
            if let Some(e) = w.get_mut(i * n + j) {
                *e = rounded.value;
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
            if let Ok(q) = divide10(Wide::from(at(&w, i, j)), pivot)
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

/// Returns the determinant of the matrix whose LU decomposition is `lu` with the pivot
/// record `pivots`.
///
/// The determinant is the product of the diagonal, negated for each column `j` (the last
/// included) whose entry `pivots[j]` is not `j`. The product starts from 1 and is
/// multiplied by the diagonal elements in order, each partial product truncated to 13
/// digits. It is rounded once, so partial products outside the range of a `Real` do not
/// overflow or underflow while the final value is in range.
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::{determinant, lu_decompose};
/// use hp15c_core::Real;
///
/// // A singular matrix: the zero pivot is replaced, so the determinant is 2×10⁻¹⁰ and not 0.
/// let singular = [2_u8, 2, 2, 2].map(Real::from);
/// let lu = lu_decompose(&singular, 2).value;
/// let det = determinant(&lu.elements, &lu.pivots, 2);
/// assert_eq!(det.value, "2e-10".parse()?);
/// # Ok::<(), hp15c_core::ParseRealError>(())
/// ```
pub fn determinant(lu: &[Real], pivots: &[usize], n: usize) -> Arith {
    let g = Grid { data: lu, cols: n };
    let negative = pivots.iter().enumerate().filter(|&(j, &p)| p != j).count() % 2 == 1;
    let product = (0..n).fold(Wide::ONE, |d, j| mul13(d, Wide::from(g.at(j, j))));
    round10(if negative { product.negated() } else { product })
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::{lu_decompose, solve};
/// use hp15c_core::Real;
///
/// // 2x + y = 3 and x + 3y = 5.
/// let a = [2_u8, 1, 1, 3].map(Real::from);
/// let lu = lu_decompose(&a, 2).value;
/// let b = [3_u8, 5].map(Real::from);
/// let x = solve(&lu.elements, &lu.pivots, 2, &b, 1)?;
/// assert_eq!(x.value, ["0.8".parse()?, "1.4".parse()?]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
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
    let mut overflow = false;
    let at = |x: &[Real], r: usize, c: usize| x.get(r * cols + c).copied().or_invariant(Real::ZERO);
    for c in 0..cols {
        for i in 0..n {
            let r = round10(subtract_dot(
                at(&x, i, c),
                (0..i).map(|k| (l.at(i, k), at(&x, k, c))),
            ));
            overflow |= r.overflow;
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = r.value;
            }
        }
        for i in (0..n).rev() {
            let numerator =
                subtract_dot(at(&x, i, c), (i + 1..n).map(|k| (l.at(i, k), at(&x, k, c))));
            let q = divide10(numerator, l.at(i, i))?;
            overflow |= q.overflow;
            if let Some(e) = x.get_mut(i * cols + c) {
                *e = q.value;
            }
        }
    }
    Ok(Arith { value: x, overflow })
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
///
/// # Examples
///
/// ```
/// use hp15c_core::math::linalg::{lu_decompose, scaled_inverse};
/// use hp15c_core::Real;
///
/// let a = [2_u8, 1, 1, 3].map(Real::from);
/// let lu = lu_decompose(&a, 2).value;
/// let inverse = scaled_inverse(&lu.elements, &lu.pivots, 2, Real::ONE)?;
/// let expected: [Real; 4] = ["0.6".parse()?, "-0.2".parse()?, "-0.2".parse()?, "0.4".parse()?];
/// assert_eq!(inverse.value, expected);
/// // With a scale, each element is multiplied: 5·A⁻¹.
/// let scaled = scaled_inverse(&lu.elements, &lu.pivots, 2, Real::from(5_u8))?;
/// let expected: [Real; 4] = ["3".parse()?, "-1".parse()?, "-1".parse()?, "2".parse()?];
/// assert_eq!(scaled.value, expected);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn scaled_inverse(
    lu: &[Real],
    pivots: &[usize],
    n: usize,
    scale: Real,
) -> Result<Arith<Vec<Real>>, Error> {
    let g = Grid { data: lu, cols: n };
    let mut overflow = false;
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
            let q = divide10(numerator, g.at(i, i))?;
            overflow |= q.overflow;
            if let Some(slot) = iu.get_mut(i * n + j) {
                *slot = q.value;
            }
        }
    }
    let mut il = vec![Real::ZERO; n * n];
    for j in 0..n {
        for i in j..n {
            let e = if i == j { Real::ONE } else { Real::ZERO };
            let r = round10(subtract_dot(
                e,
                (j..i).rev().map(|k| {
                    (
                        g.at(i, k),
                        il.get(k * n + j).copied().or_invariant(Real::ZERO),
                    )
                }),
            ));
            overflow |= r.overflow;
            if let Some(slot) = il.get_mut(i * n + j) {
                *slot = r.value;
            }
        }
    }
    let (giu, gil) = (Grid { data: &iu, cols: n }, Grid { data: &il, cols: n });
    let mut inverse = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let sum = dot13((i.max(j + 1)..n).map(|k| (giu.at(i, k), gil.at(k, j))));
            let r = round10(add13(sum, Wide::from(giu.at(i, j))));
            overflow |= r.overflow;
            inverse.push(r.value);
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
            let r = e.times(scale);
            overflow |= r.overflow;
            *e = r.value;
        }
    }
    Ok(Arith {
        value: inverse,
        overflow,
    })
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
        assert_eq!(sum.round().value, -e(1_000_000_001, -9));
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
}
