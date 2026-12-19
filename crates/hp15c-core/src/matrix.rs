//! Register values, matrix descriptors and the five matrices A to E.
//!
//! A register of the stack or of storage holds a [`Value`]: a number, or the descriptor
//! of one of the matrices. A [`Matrix`] has its own rows, columns and elements; the
//! calculator keeps the five of them in [`Matrices`], together with the result matrix.
//! Every element takes one register of the pool shared with data registers, program
//! memory and the complex stack, at most [`MAX_ELEMENTS`] in all (Owner's Handbook
//! pp. 140 and 218). Single elements are read and written through R0 and R1, or through
//! the stack, by the STO and RCL forms in [`Op`](crate::Op).

use crate::error::Error;
use crate::invariant::Invariant;
use crate::keys::Key;
#[cfg(feature = "serde")]
use crate::memory::POOL_REGISTERS;
use crate::number::Real;
use std::fmt;

/// The most elements all five matrices can hold together: the whole pool.
#[cfg(feature = "serde")]
pub const MAX_ELEMENTS: usize = POOL_REGISTERS;

/// One of the five matrices, A to E.
///
/// The name is also what a matrix descriptor holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MatrixName {
    /// Matrix A.
    A,
    /// Matrix B.
    B,
    /// Matrix C.
    C,
    /// Matrix D.
    D,
    /// Matrix E.
    E,
}

impl MatrixName {
    /// The five names in order.
    pub const ALL: [MatrixName; 5] = [
        MatrixName::A,
        MatrixName::B,
        MatrixName::C,
        MatrixName::D,
        MatrixName::E,
    ];

    /// The keys that name the matrices as an argument, in the order of [`MatrixName::ALL`]:
    /// `√x`, `eˣ`, `10ˣ`, `yˣ` and `1/x`.
    const KEYS: [Key; 5] = [Key::Sqrt, Key::Ex, Key::TenX, Key::Yx, Key::Reciprocal];

    /// The matrix named by one of the keys A to E, or `None` for any other key.
    pub(crate) fn from_key(key: Key) -> Option<MatrixName> {
        MatrixName::KEYS
            .iter()
            .zip(MatrixName::ALL)
            .find_map(|(&k, name)| (k == key).then_some(name))
    }

    /// The key that names the matrix as an argument.
    pub(crate) fn key(self) -> Key {
        MatrixName::KEYS
            .get(self.index())
            .copied()
            .or_invariant(Key::Sqrt)
    }

    /// The position of the matrix: 0 for A to 4 for E.
    pub fn index(self) -> usize {
        match self {
            MatrixName::A => 0,
            MatrixName::B => 1,
            MatrixName::C => 2,
            MatrixName::D => 3,
            MatrixName::E => 4,
        }
    }

    /// The name at position `n` (0 for A to 4 for E), or `None` above 4.
    pub fn from_index(n: usize) -> Option<MatrixName> {
        MatrixName::ALL.get(n).copied()
    }

    /// The capital letter, `A` to `E`.
    pub fn letter(self) -> char {
        match self {
            MatrixName::A => 'A',
            MatrixName::B => 'B',
            MatrixName::C => 'C',
            MatrixName::D => 'D',
            MatrixName::E => 'E',
        }
    }

    /// The letter as the seven-segment display draws it: `A`, `b`, `C`, `d` and `E`.
    ///
    /// The Handbook shows B as `b` (pp. 140, 142 and 149). `d` for D is the same
    /// seven-segment shape and is not shown in the Handbook.
    pub fn display_letter(self) -> char {
        match self {
            MatrixName::B => 'b',
            MatrixName::D => 'd',
            other => other.letter(),
        }
    }
}

impl fmt::Display for MatrixName {
    /// Formats as the capital letter, `A` to `E`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.letter())
    }
}

/// What a stack or storage register holds: a number or a matrix descriptor.
///
/// A descriptor names one of the matrices A to E. It moves through ENTER, `x⇄y`, `R↓`,
/// STO, RCL and the other stack operations like a number, but any operation that needs
/// a number fails with Error 1 when it meets one (Owner's Handbook pp. 148, 175 and
/// 206).
///
/// With the `serde` feature a number is written as the number and a descriptor as the
/// letter of the matrix, so that the saved form of a number does not change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum Value {
    /// A number.
    Number(Real),
    /// The descriptor of a matrix.
    Matrix(MatrixName),
}

impl Value {
    /// The number, or `None` for a descriptor.
    pub fn as_number(self) -> Option<Real> {
        match self {
            Value::Number(x) => Some(x),
            Value::Matrix(_) => None,
        }
    }

    /// The matrix the descriptor names, or `None` for a number.
    pub fn as_matrix(self) -> Option<MatrixName> {
        match self {
            Value::Number(_) => None,
            Value::Matrix(name) => Some(name),
        }
    }

    /// The number, or zero for a descriptor.
    pub(crate) fn number_or_zero(self) -> Real {
        self.as_number().unwrap_or(Real::ZERO)
    }

    /// The number a function can work on.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMatrixOperation`] (Error 1) for a descriptor.
    pub fn number(self) -> Result<Real, Error> {
        self.as_number().ok_or(Error::ImproperMatrixOperation)
    }
}

impl From<Real> for Value {
    fn from(x: Real) -> Value {
        Value::Number(x)
    }
}

impl From<MatrixName> for Value {
    fn from(name: MatrixName) -> Value {
        Value::Matrix(name)
    }
}

/// One matrix: its rows, columns, elements and whether it holds an LU decomposition.
///
/// Elements are stored row by row. A matrix is either 0 × 0 (the initial size) or has at
/// least one row and one column, and never more than 64 elements. The LU
/// flag is shown as two dashes after the name in the display of its descriptor. MATRIX 9
/// (determinant), ÷ with a matrix in X and the matrix operations that store their result
/// in an LU form set it (Owner's Handbook p. 148); DIM and storing a number in every
/// element clear it. Storing a single element clears it only for element (2, 2); see the
/// pivot record below. Only a square matrix of at least 2 × 2 can have it: a 1 × 1 result is
/// an ordinary matrix (check 96 in `docs/checks-round4.md`).
///
/// A matrix in LU form also carries the pivot record of its decomposition. Entries are
/// counted from 0, rows and columns of elements from 1: entry `j` is the row (from 0)
/// chosen as pivot in column `j` (`j` itself if none), so that rows `j` and entry `j`
/// were exchanged. The real calculator hides entry `j` in the sign nibble of diagonal
/// element (`j` + 1, `j` + 1); here it is a separate list, empty while the flag is
/// clear. It is set and cleared together with the flag and copied with the matrix.
///
/// Writing any number to diagonal element (`j` + 1, `j` + 1) sets entry `j` to 0,
/// whatever the value; writes to other elements change only the value. The matrix is an
/// LU form while entry 1 is at least 1, so a write to element (2, 2) clears the flag and
/// the record. This follows the original HP-15C firmware, run in a microcode simulator
/// (2026-12-13), which reproduces the readings of the real calculator in checks 91 and
/// 93 to 98 of `docs/checks-round4.md`. Checks 76, 90 and 92 measured on the real
/// calculator which writes keep the flag, and check 60 in `docs/checks-round3.md` wrote
/// to (2, 2).
///
/// With the `serde` feature, deserializing fails if the number of elements is not rows
/// times columns, if only one of rows and columns is 0, if there are more than
/// 64 elements, if the LU flag is set on a matrix that is not square or is 1 × 1, or if
/// the pivot record is not empty without the flag and a valid record (one entry per row,
/// entries from 0 to the last row, entry 1 at least 1) with it. A missing pivot record
/// loads as an empty one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "MatrixRepr"))]
pub struct Matrix {
    rows: usize,
    cols: usize,
    elements: Vec<Real>,
    lu: bool,
    pivots: Vec<usize>,
}

/// The shape of [`Matrix`] before it is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct MatrixRepr {
    rows: usize,
    cols: usize,
    elements: Vec<Real>,
    lu: bool,
    #[serde(default)]
    pivots: Vec<usize>,
}

#[cfg(feature = "serde")]
impl TryFrom<MatrixRepr> for Matrix {
    type Error = String;

    fn try_from(v: MatrixRepr) -> Result<Self, String> {
        if v.rows > MAX_ELEMENTS || v.cols > MAX_ELEMENTS {
            return Err(format!("a {} × {} matrix is too large", v.rows, v.cols));
        }
        if (v.rows == 0) != (v.cols == 0) {
            return Err(format!(
                "a matrix with {} rows and {} columns must be 0 × 0",
                v.rows, v.cols
            ));
        }
        if v.elements.len() != v.rows * v.cols {
            return Err(format!(
                "{} elements stored in a {} × {} matrix",
                v.elements.len(),
                v.rows,
                v.cols
            ));
        }
        if v.elements.len() > MAX_ELEMENTS {
            return Err(format!("{} elements in one matrix", v.elements.len()));
        }
        if v.lu && (v.rows != v.cols || v.rows < 2) {
            return Err("only a square matrix of 2 × 2 or more can be in LU form".to_string());
        }
        if v.lu {
            let valid = v.pivots.len() == v.rows
                && v.pivots.iter().all(|&p| p < v.rows)
                && v.pivots.get(1).is_some_and(|&p| p >= 1);
            if !valid {
                return Err(format!(
                    "{:?} is not a pivot record for a {} × {} matrix in LU form",
                    v.pivots, v.rows, v.cols
                ));
            }
        } else if !v.pivots.is_empty() {
            return Err("a pivot record on a matrix that is not in LU form".to_string());
        }
        Ok(Matrix {
            rows: v.rows,
            cols: v.cols,
            elements: v.elements,
            lu: v.lu,
            pivots: v.pivots,
        })
    }
}

impl Matrix {
    /// The number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The number of columns.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// The number of elements, which is rows times columns.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Whether the matrix is 0 × 0.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Whether the matrix holds an LU decomposition.
    pub fn is_lu(&self) -> bool {
        self.lu
    }

    /// The elements row by row.
    pub fn elements(&self) -> &[Real] {
        &self.elements
    }

    /// The pivot record of the LU decomposition: entry `j` is the row chosen as pivot in
    /// column `j` and exchanged with row `j`, counted from 0; a write to diagonal element
    /// (`j` + 1, `j` + 1) sets it to 0. Empty unless [`Matrix::is_lu`].
    pub fn pivots(&self) -> &[usize] {
        &self.pivots
    }

    /// The element in `row` and `column`, both counted from 1, or `None` outside the
    /// matrix.
    pub fn get(&self, row: usize, column: usize) -> Option<Real> {
        if row == 0 || column == 0 || row > self.rows || column > self.cols {
            return None;
        }
        self.elements
            .get((row - 1) * self.cols + column - 1)
            .copied()
    }

    /// Stores `value` in the element in `row` and `column`, both counted from 1, and
    /// returns whether the element exists. Every element write goes through here.
    ///
    /// In an LU form only the diagonal elements matter, and only for the mark and the
    /// row exchanges coded in them:
    ///
    /// - A write to element (2, 2) clears the LU flag and the pivot record.
    /// - A write to another diagonal element (k, k) keeps the flag and sets entry k − 1
    ///   of the pivot record to 0, whatever the value (so `0` there makes a zero pivot).
    /// - A write to any other element changes only the value.
    ///
    /// This holds for every kind of write, with the value already there or another one.
    /// The rule is that of the original HP-15C firmware, run in a microcode simulator
    /// (2026-12-13), which reproduces the real calculator's readings in checks 91 and 93
    /// to 98 of `docs/checks-round4.md`. Checks 76, 90 and 92 measured on the real
    /// calculator which writes keep the flag; check 60 in `docs/checks-round3.md` wrote to
    /// (2, 2).
    fn set(&mut self, row: usize, column: usize, value: Real) -> bool {
        if row == 0 || column == 0 || row > self.rows || column > self.cols {
            return false;
        }
        match self.elements.get_mut((row - 1) * self.cols + column - 1) {
            Some(element) => {
                *element = value;
                if self.lu && row == column {
                    if row == 2 {
                        self.lu = false;
                        self.pivots.clear();
                    } else if let Some(pivot) = self.pivots.get_mut(row - 1) {
                        *pivot = 0;
                    }
                }
                true
            }
            None => false,
        }
    }

    /// Gives the matrix `rows` × `cols`, keeping the elements in row order: extras are
    /// dropped from the end and zeros are added at the end (Owner's Handbook pp. 142
    /// and 143). Either count being 0 gives 0 × 0. The LU flag and the pivot record are
    /// cleared.
    fn dimension(&mut self, rows: usize, cols: usize) {
        let (rows, cols) = if rows == 0 || cols == 0 {
            (0, 0)
        } else {
            (rows, cols)
        };
        self.rows = rows;
        self.cols = cols;
        self.elements.resize(rows * cols, Real::ZERO);
        self.lu = false;
        self.pivots.clear();
    }
}

/// The five matrices A to E and the designated result matrix.
///
/// All matrices start 0 × 0 and the result matrix is A. [`Matrices`] does not know the
/// size of the shared pool: the caller checks that the new element count fits (with
/// [`Matrices::count_with`]) before it changes a dimension.
///
/// With the `serde` feature, deserializing fails if a matrix is invalid (see
/// [`Matrix`]) or the matrices hold more than [`MAX_ELEMENTS`] elements together.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "MatricesRepr"))]
pub(crate) struct Matrices {
    matrices: [Matrix; 5],
    result: MatrixName,
}

/// The shape of [`Matrices`] before its total is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct MatricesRepr {
    matrices: [Matrix; 5],
    result: MatrixName,
}

#[cfg(feature = "serde")]
impl TryFrom<MatricesRepr> for Matrices {
    type Error = String;

    fn try_from(v: MatricesRepr) -> Result<Self, String> {
        let total: usize = v.matrices.iter().map(Matrix::len).sum();
        if total > MAX_ELEMENTS {
            return Err(format!("{total} matrix elements, at most {MAX_ELEMENTS}"));
        }
        Ok(Matrices {
            matrices: v.matrices,
            result: v.result,
        })
    }
}

impl Default for Matrices {
    fn default() -> Self {
        Matrices {
            matrices: Default::default(),
            result: MatrixName::A,
        }
    }
}

impl Matrices {
    /// The matrix called `name`.
    pub fn get(&self, name: MatrixName) -> &Matrix {
        &self.matrices[name.index()]
    }

    /// The designated result matrix.
    pub fn result(&self) -> MatrixName {
        self.result
    }

    /// The elements of all five matrices together, which is the number of pool
    /// registers they take.
    pub fn count(&self) -> usize {
        self.matrices.iter().map(Matrix::len).sum()
    }

    /// The elements of all five matrices together if `name` had `len` elements.
    pub fn count_with(&self, name: MatrixName, len: usize) -> usize {
        (self.count() - self.get(name).len()).saturating_add(len)
    }

    /// Designates the result matrix.
    pub(crate) fn set_result(&mut self, name: MatrixName) {
        self.result = name;
    }

    /// Dimensions matrix `name` to `rows` × `cols` as [`Matrix::dimension`] says.
    pub(crate) fn dimension(&mut self, name: MatrixName, rows: usize, cols: usize) {
        self.matrices[name.index()].dimension(rows, cols);
    }

    /// Stores `value` in the element of `name` in `row` and `column`, both counted from 1,
    /// and returns whether the element exists. The LU flag and pivot record of `name` are
    /// changed as [`Matrix::set`] says.
    pub(crate) fn set_element(
        &mut self,
        name: MatrixName,
        row: usize,
        column: usize,
        value: Real,
    ) -> bool {
        self.matrices[name.index()].set(row, column, value)
    }

    /// Dimensions all five matrices 0 × 0.
    pub(crate) fn clear_all(&mut self) {
        for m in &mut self.matrices {
            m.dimension(0, 0);
        }
    }

    /// Stores `value` in every element of `name`. The LU flag and pivot record are
    /// cleared.
    pub(crate) fn fill(&mut self, name: MatrixName, value: Real) {
        let m = &mut self.matrices[name.index()];
        m.elements.fill(value);
        m.lu = false;
        m.pivots.clear();
    }

    /// Gives `name` the size `rows` × `cols` and the `elements` (row by row), as the
    /// result of a matrix operation. A non-empty `pivots` makes it an LU form with that
    /// pivot record, except for a 1 × 1 matrix, which is never one and drops them (check 96
    /// in `docs/checks-round4.md`); an empty one clears the LU flag.
    ///
    /// The caller has checked that `elements` has `rows * cols` entries, that the pool
    /// has room, and that `pivots` is empty or a valid record for a square matrix.
    pub(crate) fn replace(
        &mut self,
        name: MatrixName,
        rows: usize,
        cols: usize,
        elements: Vec<Real>,
        pivots: Vec<usize>,
    ) {
        let lu = !pivots.is_empty() && rows > 1;
        self.matrices[name.index()] = Matrix {
            rows,
            cols,
            elements,
            lu,
            pivots: if lu { pivots } else { Vec::new() },
        };
    }

    /// Makes `to` a copy of `from`: same size, elements, LU flag and pivot record.
    pub(crate) fn copy(&mut self, from: MatrixName, to: MatrixName) {
        if from != to {
            self.matrices[to.index()] = self.matrices[from.index()].clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u32) -> Real {
        Real::from(v)
    }

    #[test]
    fn letter_keys_are_a_bijection() {
        for name in MatrixName::ALL {
            assert_eq!(MatrixName::from_key(name.key()), Some(name));
        }
        let named: Vec<MatrixName> = Key::ALL
            .into_iter()
            .filter_map(MatrixName::from_key)
            .collect();
        assert_eq!(named, MatrixName::ALL);
    }

    #[test]
    fn names_and_values() {
        for (i, name) in MatrixName::ALL.into_iter().enumerate() {
            assert_eq!(name.index(), i);
            assert_eq!(MatrixName::from_index(i), Some(name));
        }
        assert_eq!(MatrixName::from_index(5), None);
        assert_eq!(MatrixName::B.letter(), 'B');
        assert_eq!(MatrixName::B.display_letter(), 'b');
        assert_eq!(MatrixName::C.to_string(), "C");
        let v = Value::from(MatrixName::D);
        assert_eq!(v.as_matrix(), Some(MatrixName::D));
        assert_eq!(v.as_number(), None);
        assert_eq!(v.number_or_zero(), Real::ZERO);
        assert_eq!(v.number(), Err(Error::ImproperMatrixOperation));
        assert_eq!(Value::from(n(3)).number(), Ok(n(3)));
    }

    #[test]
    fn dimension_keeps_row_order() {
        // The 2×3 matrix of the Handbook (p. 142) becomes 2×2, then 2×4.
        let mut m = Matrices::default();
        m.dimension(MatrixName::A, 2, 3);
        for (i, e) in m.matrices[0].elements.iter_mut().enumerate() {
            *e = n(u32::try_from(i).unwrap() + 1);
        }
        let start = m.clone();
        m.dimension(MatrixName::A, 2, 2);
        let a = m.get(MatrixName::A);
        assert_eq!((a.rows(), a.cols()), (2, 2));
        assert_eq!(a.elements(), [n(1), n(2), n(3), n(4)]);
        // From the 2×3 again: 2×4 keeps the six values and adds two zeros.
        let mut m = start;
        m.dimension(MatrixName::A, 2, 4);
        let a = m.get(MatrixName::A);
        assert_eq!(
            a.elements(),
            [n(1), n(2), n(3), n(4), n(5), n(6), n(0), n(0)]
        );
        assert_eq!(a.get(1, 4), Some(n(4)));
        assert_eq!(a.get(2, 1), Some(n(5)));
        assert_eq!(a.get(2, 4), Some(n(0)));
        assert_eq!(a.get(3, 1), None);
        assert_eq!(a.get(0, 1), None);
        m.dimension(MatrixName::A, 0, 5);
        assert!(m.get(MatrixName::A).is_empty());
        assert_eq!(m.get(MatrixName::A).cols(), 0);
    }

    #[test]
    fn set_element_checks_the_bounds() {
        let mut m = Matrices::default();
        m.dimension(MatrixName::A, 2, 3);
        assert!(m.set_element(MatrixName::A, 2, 3, n(9)));
        assert_eq!(m.get(MatrixName::A).get(2, 3), Some(n(9)));
        assert_eq!(m.get(MatrixName::A).elements()[5], n(9));
        for (row, column) in [(0, 1), (1, 0), (3, 1), (1, 4)] {
            assert!(!m.set_element(MatrixName::A, row, column, n(1)));
        }
        assert!(!m.set_element(MatrixName::B, 1, 1, n(1)));
        assert_eq!(m.get(MatrixName::A).elements()[..5], [n(0); 5]);
    }

    #[test]
    fn count_fill_copy_and_clear() {
        let mut m = Matrices::default();
        assert_eq!((m.count(), m.result()), (0, MatrixName::A));
        m.dimension(MatrixName::B, 2, 3);
        m.dimension(MatrixName::C, 1, 4);
        assert_eq!(m.count(), 10);
        assert_eq!(m.count_with(MatrixName::B, 20), 24);
        assert_eq!(m.count_with(MatrixName::A, 5), 15);
        m.fill(MatrixName::B, n(7));
        assert_eq!(m.get(MatrixName::B).elements(), [n(7); 6]);
        m.copy(MatrixName::B, MatrixName::C);
        assert_eq!(m.get(MatrixName::C), m.get(MatrixName::B));
        m.copy(MatrixName::C, MatrixName::C);
        assert_eq!(m.count(), 12);
        m.set_result(MatrixName::E);
        m.clear_all();
        assert_eq!((m.count(), m.result()), (0, MatrixName::E));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn value_serialization_keeps_numbers_plain() {
        let number = serde_json::to_value(Value::from(n(5))).unwrap();
        assert_eq!(number, serde_json::to_value(n(5)).unwrap());
        let matrix = serde_json::to_value(Value::from(MatrixName::C)).unwrap();
        assert_eq!(matrix, serde_json::json!("C"));
        for v in [Value::from(n(5)), Value::from(MatrixName::E)] {
            let back: Value = serde_json::from_value(serde_json::to_value(v).unwrap()).unwrap();
            assert_eq!(back, v);
        }
        assert!(serde_json::from_value::<Value>(serde_json::json!("F")).is_err());
    }

    /// A 2×2 matrix in LU form with the pivot record `pivots`.
    fn lu_matrices(pivots: Vec<usize>) -> Matrices {
        let mut m = Matrices::default();
        m.replace(MatrixName::A, 2, 2, vec![n(1), n(2), n(3), n(4)], pivots);
        m
    }

    #[test]
    fn lu_flag_and_pivot_record_go_together() {
        let mut m = lu_matrices(vec![1, 1]);
        let a = m.get(MatrixName::A);
        assert!(a.is_lu());
        assert_eq!(a.pivots(), [1, 1]);
        // Storing in (2, 2) loses both, even if the value is the one already there
        // (check 60 in docs/checks-round3.md; checks 76 and 90 in docs/checks-round4.md).
        for value in [n(9), n(4)] {
            let mut stored = m.clone();
            assert!(stored.set_element(MatrixName::A, 2, 2, value));
            assert!(!stored.get(MatrixName::A).is_lu());
            assert!(stored.get(MatrixName::A).pivots().is_empty());
        }
        // The other elements of a 2 x 2 keep the form (checks 76, 90 and 91); (1, 1) drops
        // the exchange of column 1 (check 93).
        for (row, column, pivots) in [(1, 2, [1, 1]), (2, 1, [1, 1]), (1, 1, [0, 1])] {
            for value in [n(9), n(if (row, column) == (1, 1) { 1 } else { 2 })] {
                let mut stored = m.clone();
                assert!(stored.set_element(MatrixName::A, row, column, value));
                let a = stored.get(MatrixName::A);
                assert!(a.is_lu(), "({row}, {column})");
                assert_eq!(a.pivots(), pivots, "({row}, {column})");
                assert_eq!(a.get(row, column), Some(value));
            }
        }
        // A failed store changes nothing.
        let mut missed = m.clone();
        assert!(!missed.set_element(MatrixName::A, 3, 1, n(9)));
        assert_eq!(missed, m);
        // A copy carries both.
        m.copy(MatrixName::A, MatrixName::B);
        assert_eq!(m.get(MatrixName::B), m.get(MatrixName::A));
        assert_eq!(m.get(MatrixName::B).pivots(), [1, 1]);
        // DIM, a fill and a result without a record clear both.
        let mut dimmed = m.clone();
        dimmed.dimension(MatrixName::A, 2, 3);
        assert!(!dimmed.get(MatrixName::A).is_lu());
        assert!(dimmed.get(MatrixName::A).pivots().is_empty());
        let mut filled = m.clone();
        filled.fill(MatrixName::A, n(5));
        assert!(!filled.get(MatrixName::A).is_lu());
        assert!(filled.get(MatrixName::A).pivots().is_empty());
        let mut replaced = m;
        replaced.replace(MatrixName::A, 2, 2, vec![n(0); 4], Vec::new());
        assert!(!replaced.get(MatrixName::A).is_lu());
        assert!(replaced.get(MatrixName::A).pivots().is_empty());
    }

    #[test]
    fn a_write_to_the_diagonal_of_a_3x3_sets_that_entry_to_0() {
        // Checks 92 and 94 to 98 in docs/checks-round4.md: (2, 2) clears the form, every
        // other element keeps it, and a diagonal write sets its pivot entry to 0.
        let mut m = Matrices::default();
        let nine: Vec<_> = (1..=9).map(n).collect();
        m.replace(MatrixName::A, 3, 3, nine, vec![2, 2, 2]);
        for (row, column) in [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)] {
            let mut stored = m.clone();
            stored.set_element(MatrixName::A, row, column, n(0));
            assert!(stored.get(MatrixName::A).is_lu(), "({row}, {column})");
            assert_eq!(stored.get(MatrixName::A).pivots(), [2, 2, 2]);
        }
        let mut stored = m.clone();
        stored.set_element(MatrixName::A, 1, 1, n(0));
        assert_eq!(stored.get(MatrixName::A).pivots(), [0, 2, 2]);
        let mut stored = m.clone();
        stored.set_element(MatrixName::A, 3, 3, n(5));
        assert_eq!(stored.get(MatrixName::A).pivots(), [2, 2, 0]);
        let mut stored = m.clone();
        stored.set_element(MatrixName::A, 2, 2, n(0));
        assert!(!stored.get(MatrixName::A).is_lu());
        assert!(stored.get(MatrixName::A).pivots().is_empty());
    }

    #[test]
    fn a_1x1_matrix_is_never_in_lu_form() {
        // Check 96 in docs/checks-round4.md.
        let mut m = Matrices::default();
        m.replace(MatrixName::A, 1, 1, vec![n(5)], vec![0]);
        assert!(!m.get(MatrixName::A).is_lu());
        assert!(m.get(MatrixName::A).pivots().is_empty());
        assert_eq!(m.get(MatrixName::A).get(1, 1), Some(n(5)));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_a_1x1_lu_form() {
        let json = serde_json::json!({
            "rows": 1, "cols": 1, "elements": [n(5)], "lu": true, "pivots": [0]
        });
        assert!(serde_json::from_value::<Matrix>(json).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_checks_the_pivot_record() {
        let json = serde_json::to_value(lu_matrices(vec![1, 1])).unwrap();
        let back: Matrices = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(back, lu_matrices(vec![1, 1]));
        let with_pivots = |pivots: serde_json::Value, lu: bool| {
            let mut value = json.clone();
            value["matrices"][0]["pivots"] = pivots;
            value["matrices"][0]["lu"] = lu.into();
            serde_json::from_value::<Matrices>(value)
        };
        // Valid records for 2 × 2: any row for each entry, entry 1 at least 1.
        assert!(with_pivots(serde_json::json!([0, 1]), true).is_ok());
        assert!(with_pivots(serde_json::json!([1, 1]), true).is_ok());
        // Wrong length, entry out of range, entry 1 below 1.
        assert!(with_pivots(serde_json::json!([]), true).is_err());
        assert!(with_pivots(serde_json::json!([0]), true).is_err());
        assert!(with_pivots(serde_json::json!([0, 1, 1]), true).is_err());
        assert!(with_pivots(serde_json::json!([2, 1]), true).is_err());
        assert!(with_pivots(serde_json::json!([0, 0]), true).is_err());
        assert!(with_pivots(serde_json::json!([1, 0]), true).is_err());
        // A saved matrix without the field loads when it is not in LU form.
        let without_field = |lu: bool| {
            let mut value = json.clone();
            value["matrices"][0]["lu"] = lu.into();
            if let Some(a) = value["matrices"][0].as_object_mut() {
                a.remove("pivots");
            }
            serde_json::from_value::<Matrices>(value)
        };
        assert!(without_field(false).is_ok());
        assert!(without_field(true).is_err());
        // A record without the flag.
        assert!(with_pivots(serde_json::json!([0, 1]), false).is_err());
        assert!(with_pivots(serde_json::json!([]), false).is_ok());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_checks_matrix_shape() {
        let mut m = Matrices::default();
        m.dimension(MatrixName::A, 2, 2);
        let json = serde_json::to_value(&m).unwrap();
        assert_eq!(serde_json::from_value::<Matrices>(json.clone()).unwrap(), m);
        let edit = |f: &dyn Fn(&mut serde_json::Value)| {
            let mut value = json.clone();
            f(&mut value["matrices"][0]);
            serde_json::from_value::<Matrices>(value)
        };
        assert!(edit(&|a| a["rows"] = 3.into()).is_err());
        assert!(edit(&|a| a["elements"] = serde_json::json!([])).is_err());
        // The LU flag needs a pivot record.
        assert!(edit(&|a| a["lu"] = true.into()).is_err());
        assert!(edit(&|a| a["cols"] = 1.into()).is_err());
        assert!(edit(&|a| a["rows"] = 0.into()).is_err());
        // 65 elements in one matrix.
        let zero = serde_json::to_value(Real::ZERO).unwrap();
        let too_many = edit(&|a| {
            a["rows"] = 13.into();
            a["cols"] = 5.into();
            a["elements"] = serde_json::Value::Array(vec![zero.clone(); 65]);
        });
        assert!(too_many.is_err());
        // 40 elements in two matrices.
        let mut value = json.clone();
        for i in 0..2 {
            value["matrices"][i]["rows"] = 8.into();
            value["matrices"][i]["cols"] = 5.into();
            value["matrices"][i]["elements"] = serde_json::Value::Array(vec![zero.clone(); 40]);
        }
        assert!(serde_json::from_value::<Matrices>(value).is_err());
    }
}
