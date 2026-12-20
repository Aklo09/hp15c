//! The matrix operations of the Owner's Handbook, Section 12 (pp. 147 to 160 and 174 to
//! 179) and Appendix A: `+ − × ÷`, CHS and 1/x with a descriptor, MATRIX 4 to 9, and the
//! complex-matrix transforms Py,x, Cy,x and MATRIX 2 and 3 (pp. 160 to 172).
//!
//! Every operation works in three steps: check the arguments (Error 11 for an improper
//! matrix argument), check that the result fits the register pool (Error 10), then compute
//! everything into temporaries (Error 0 for a division by zero) and only then change the
//! matrices and the stack. An operation that fails therefore changes nothing: no element,
//! no LU flag, no stack register, no LASTx and no flag 9. The arithmetic itself is in
//! [`math::linalg`](crate::math::linalg).
//!
//! `R` below is the designated result matrix, `X` and `Y` the stack registers. A "scalar"
//! is a number in X or Y; in complex mode it is the real part, because matrices ignore
//! complex mode.

use crate::Calculator;
use crate::error::Error;
use crate::math::linalg;
use crate::matrix::{MatrixName, Value};
use crate::number::{Arith, Real};
use crate::op::{ArithOp, MatrixFn};

/// The four rearrangements of a complex matrix (pp. 160 to 166).
///
/// ZC is `m × 2n` with each complex element in two adjacent columns, ZP is `2m × n` with
/// the real parts above the imaginary parts, and Z̃ is `2m × 2n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ComplexTransform {
    /// Py,x: ZC to ZP.
    ZcToZp,
    /// Cy,x: ZP to ZC.
    ZpToZc,
    /// MATRIX 2: ZP to Z̃.
    ZpToTilde,
    /// MATRIX 3: Z̃ to ZP.
    TildeToZp,
}

/// A matrix an operation reads: a copy, so the operation can write to the same matrix
/// while it still uses the old elements.
struct Operand {
    name: MatrixName,
    rows: usize,
    cols: usize,
    elements: Vec<Real>,
    /// The pivot record if the matrix is an LU form.
    lu: Option<Vec<usize>>,
}

impl Operand {
    fn is_square(&self) -> bool {
        self.rows == self.cols
    }
}

/// One matrix to rewrite when the operation succeeds.
struct Write {
    name: MatrixName,
    rows: usize,
    cols: usize,
    elements: Vec<Real>,
    /// The pivot record if the new contents are an LU decomposition.
    lu: Option<Vec<usize>>,
}

/// How the operation moves the stack.
enum StackEffect {
    /// No register changes (CHS, MATRIX 4).
    Keep,
    /// Like a two-number function: LASTx takes X, X takes the value, Y←Z, Z←T.
    Binary(Value),
    /// Like a one-number function: LASTx takes X, X takes the value.
    Unary(Value),
}

/// Everything an operation will do, worked out before anything changes.
struct Outcome {
    writes: Vec<Write>,
    stack: StackEffect,
    /// Whether a final element or number overflowed, which sets flag 9.
    overflow: bool,
}

impl Outcome {
    /// Returns an outcome that stores `elements` in `name` as a plain `rows × cols`
    /// matrix.
    fn store(
        name: MatrixName,
        rows: usize,
        cols: usize,
        result: Arith<Vec<Real>>,
        stack: StackEffect,
    ) -> Outcome {
        Outcome {
            writes: vec![Write {
                name,
                rows,
                cols,
                elements: result.value,
                lu: None,
            }],
            stack,
            overflow: result.overflow,
        }
    }
}

/// The LU decomposition of an operand: the one it holds, or a new one.
struct Decomposition {
    elements: Vec<Real>,
    pivots: Vec<usize>,
    /// Whether it was computed here, so the operand's matrix is to be replaced by it.
    fresh: bool,
    overflow: bool,
}

fn decompose(x: &Operand) -> Decomposition {
    if let Some(pivots) = &x.lu {
        return Decomposition {
            elements: x.elements.clone(),
            pivots: pivots.clone(),
            fresh: false,
            overflow: false,
        };
    }
    let lu = linalg::lu_decompose(&x.elements, x.rows);
    Decomposition {
        elements: lu.value.elements,
        pivots: lu.value.pivots,
        fresh: true,
        overflow: lu.overflow,
    }
}

/// Applies `f` to every element and gathers the values and the overflow.
fn each(
    elements: &[Real],
    f: impl Fn(Real) -> Result<Arith, Error>,
) -> Result<Arith<Vec<Real>>, Error> {
    let mut overflow = false;
    let mut out = Vec::with_capacity(elements.len());
    for &e in elements {
        let r = f(e)?;
        overflow |= r.overflow;
        out.push(r.value);
    }
    Ok(Arith {
        value: out,
        overflow,
    })
}

impl Calculator {
    /// Reads matrix `name` for an operation.
    ///
    /// A 0 × 0 matrix is an operand like any other: the operations work on it as on an
    /// empty matrix, so it is Error 11 only where its dimensions do not conform (checks
    /// 56 and 68 in `docs/checks-round3.md`).
    fn operand(&self, name: MatrixName) -> Operand {
        let m = self.matrices.get(name);
        Operand {
            name,
            rows: m.rows(),
            cols: m.cols(),
            elements: m.elements().to_vec(),
            lu: m.is_lu().then(|| m.pivots().to_vec()),
        }
    }

    /// Returns the matrix in register X.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperMatrixArgument`] if X holds a number.
    fn operand_x(&self) -> Result<Operand, Error> {
        let name = self.stack.x_value().as_matrix();
        Ok(self.operand(name.ok_or(Error::ImproperMatrixArgument)?))
    }

    /// Returns the matrix in register Y; the errors are those of
    /// [`Calculator::operand_x`].
    fn operand_y(&self) -> Result<Operand, Error> {
        let name = self.stack.y_value().as_matrix();
        Ok(self.operand(name.ok_or(Error::ImproperMatrixArgument)?))
    }

    /// Makes the changes of a successful operation.
    fn commit(&mut self, outcome: Outcome) {
        for w in outcome.writes {
            self.matrices
                .replace(w.name, w.rows, w.cols, w.elements, w.lu);
        }
        if outcome.overflow {
            self.flags.set_overflow(true);
        }
        match outcome.stack {
            StackEffect::Keep => {}
            StackEffect::Binary(v) => self.stack.binary_result_value(v),
            StackEffect::Unary(v) => self.stack.unary_result_value(v),
        }
    }

    /// Performs `+ − × ÷` when X or Y holds a descriptor (pp. 147 to 158).
    ///
    /// * Two matrices: `+` and `−` need equal sizes and give `Y ± X`; `×` gives `YX` and
    ///   needs `Y` columns = `X` rows, with `R` neither `X` nor `Y`; `÷` gives `X⁻¹Y`,
    ///   needs a square `X` with as many rows as `Y` and `R` other than `X`, and replaces
    ///   `X` by its LU decomposition unless it already is one.
    /// * A matrix and a scalar: `+ − ×` combine the scalar with every element in stack
    ///   order (`Y − X`), and `÷` divides every element by the scalar. A scalar `s` in Y
    ///   and a matrix in X gives `s × X⁻¹` for `÷`, like 1/x (*unverified*: the Handbook
    ///   does not describe it). It is computed by `linalg::scaled_inverse` from the LU
    ///   form: the inverse is formed from rounded U⁻¹ and L⁻¹, and each element is then
    ///   multiplied by `s` in one product rounded once.
    /// * The same matrix in Y and X (`A ÷ A`): the elements of Y are read before X is
    ///   replaced by its LU form, so `R` receives the identity (up to rounding) and then
    ///   X is in LU form.
    ///
    /// The result is stored in `R`, which is redimensioned; then the stack drops as for
    /// a two-number function and X holds the descriptor of `R` (p. 174).
    ///
    /// # Errors
    ///
    /// [`Error::ImproperMatrixArgument`] for an improper argument, [`Error::InsufficientMemory`]
    /// if `R` does not fit, [`Error::ImproperMatrixOperation`] if Y and X are both numbers,
    /// and [`Error::ImproperMath`] for a division by a scalar zero or by an LU form with a
    /// zero on its diagonal. Storing 0 in a diagonal element other than (2, 2) keeps the
    /// LU form, which then has that zero on its diagonal (*unverified*). Nothing changes
    /// on an error.
    pub(crate) fn matrix_arith(&mut self, op: ArithOp) -> Result<(), Error> {
        let r = self.matrices.result();
        let outcome = match (self.stack.y_value(), self.stack.x_value()) {
            (Value::Matrix(_), Value::Matrix(_)) => {
                let (y, x) = (self.operand_y()?, self.operand_x()?);
                self.matrix_with_matrix(op, r, &y, &x)?
            }
            (Value::Matrix(_), Value::Number(s)) => {
                let y = self.operand_y()?;
                self.matrix_with_scalar(op, r, &y, s, false)?
            }
            (Value::Number(s), Value::Matrix(_)) => {
                let x = self.operand_x()?;
                if op == ArithOp::Div {
                    self.inverse_outcome(r, &x, s, true)?
                } else {
                    self.matrix_with_scalar(op, r, &x, s, true)?
                }
            }
            (Value::Number(_), Value::Number(_)) => return Err(Error::ImproperMatrixOperation),
        };
        self.commit(outcome);
        Ok(())
    }

    /// Computes `Y op X` for two matrices.
    fn matrix_with_matrix(
        &self,
        op: ArithOp,
        r: MatrixName,
        y: &Operand,
        x: &Operand,
    ) -> Result<Outcome, Error> {
        let binary = |name| StackEffect::Binary(Value::Matrix(name));
        match op {
            ArithOp::Add | ArithOp::Sub => {
                if (y.rows, y.cols) != (x.rows, x.cols) {
                    return Err(Error::ImproperMatrixArgument);
                }
                self.check_matrix_room(r, y.elements.len())?;
                let mut overflow = false;
                let values = y
                    .elements
                    .iter()
                    .zip(&x.elements)
                    .map(|(&a, &b)| {
                        let v = if op == ArithOp::Add {
                            a.plus(b)
                        } else {
                            a.minus(b)
                        };
                        overflow |= v.overflow;
                        v.value
                    })
                    .collect();
                let result = Arith {
                    value: values,
                    overflow,
                };
                Ok(Outcome::store(r, y.rows, y.cols, result, binary(r)))
            }
            ArithOp::Mul => {
                if y.cols != x.rows || r == x.name || r == y.name {
                    return Err(Error::ImproperMatrixArgument);
                }
                self.check_matrix_room(r, y.rows * x.cols)?;
                let result = linalg::multiply(&y.elements, y.rows, y.cols, &x.elements, x.cols);
                Ok(Outcome::store(r, y.rows, x.cols, result, binary(r)))
            }
            ArithOp::Div => {
                if !x.is_square() || x.rows != y.rows || r == x.name {
                    return Err(Error::ImproperMatrixArgument);
                }
                self.check_matrix_room(r, y.elements.len())?;
                let lu = decompose(x);
                let solved = linalg::solve(&lu.elements, &lu.pivots, x.rows, &y.elements, y.cols)?;
                let mut outcome = Outcome::store(
                    r,
                    y.rows,
                    y.cols,
                    Arith {
                        value: solved.value,
                        overflow: solved.overflow || lu.overflow,
                    },
                    binary(r),
                );
                if lu.fresh {
                    outcome.writes.push(Write {
                        name: x.name,
                        rows: x.rows,
                        cols: x.cols,
                        elements: lu.elements,
                        lu: Some(lu.pivots),
                    });
                }
                Ok(outcome)
            }
        }
    }

    /// Computes `op` of the matrix `m` and the scalar `s`: `m op s` when `scalar_first`
    /// is false (the matrix is in Y) and `s op m` when it is true.
    ///
    /// Only `+ − ×` with the scalar first and `+ − × ÷` with the matrix first come here.
    fn matrix_with_scalar(
        &self,
        op: ArithOp,
        r: MatrixName,
        m: &Operand,
        s: Real,
        scalar_first: bool,
    ) -> Result<Outcome, Error> {
        self.check_matrix_room(r, m.elements.len())?;
        let result = each(&m.elements, |e| {
            let (a, b) = if scalar_first { (s, e) } else { (e, s) };
            match op {
                ArithOp::Add => Ok(a.plus(b)),
                ArithOp::Sub => Ok(a.minus(b)),
                ArithOp::Mul => Ok(a.times(b)),
                ArithOp::Div => a.divided_by(b),
            }
        })?;
        Ok(Outcome::store(
            r,
            m.rows,
            m.cols,
            result,
            StackEffect::Binary(Value::Matrix(r)),
        ))
    }

    /// Works out `scale × X⁻¹` to store in `R`, for 1/x (`scale` 1, `binary` false) and
    /// for a scalar divided by a matrix (`binary` true).
    ///
    /// `X` must be square. If `X` is in LU form that decomposition is used; otherwise a
    /// temporary one is, and `X` is left alone (it is overwritten only if it is `R`).
    fn inverse_outcome(
        &self,
        r: MatrixName,
        x: &Operand,
        scale: Real,
        binary: bool,
    ) -> Result<Outcome, Error> {
        if !x.is_square() {
            return Err(Error::ImproperMatrixArgument);
        }
        self.check_matrix_room(r, x.elements.len())?;
        let lu = decompose(x);
        let inverse = linalg::scaled_inverse(&lu.elements, &lu.pivots, x.rows, scale)?;
        let value = Value::Matrix(r);
        let stack = if binary {
            StackEffect::Binary(value)
        } else {
            StackEffect::Unary(value)
        };
        Ok(Outcome::store(
            r,
            x.rows,
            x.cols,
            Arith {
                value: inverse.value,
                overflow: inverse.overflow || lu.overflow,
            },
            stack,
        ))
    }

    /// Performs 1/x with a descriptor in X: `X⁻¹` into `R` (pp. 156 to 158 and the
    /// Advanced Functions Handbook p. 83). LASTx takes the descriptor of X, X takes that
    /// of `R`.
    ///
    /// # Errors
    ///
    /// As [`Calculator::matrix_arith`].
    pub(crate) fn matrix_reciprocal(&mut self) -> Result<(), Error> {
        let r = self.matrices.result();
        let x = self.operand_x()?;
        let outcome = self.inverse_outcome(r, &x, Real::ONE, false)?;
        self.commit(outcome);
        Ok(())
    }

    /// Negates every element of the matrix in X in place and clears its LU flag.
    ///
    /// This is CHS with a descriptor in X. The stack and LASTx do not change (p. 148).
    ///
    /// # Errors
    ///
    /// [`Error::ImproperMatrixArgument`] if X holds a number.
    pub(crate) fn matrix_negate(&mut self) -> Result<(), Error> {
        let x = self.operand_x()?;
        let result = Arith {
            value: x.elements.iter().map(|e| -*e).collect(),
            overflow: false,
        };
        self.commit(Outcome::store(
            x.name,
            x.rows,
            x.cols,
            result,
            StackEffect::Keep,
        ));
        Ok(())
    }

    /// Performs MATRIX 4 to 9 (pp. 148 to 160 and 174 to 179).
    ///
    /// Returns whether a running program skips its next line, which only MATRIX 7 and 8
    /// do, when X holds a number.
    ///
    /// * 4: transposes X in place.
    /// * 5: `YᵀX` into `R` (both descriptors, `R` neither of them).
    /// * 6: the residual `R − YX`, stored in `R`, which must already be `Y` rows by `X`
    ///   columns and be neither `X` nor `Y`.
    /// * 7, 8: the row norm and the Frobenius norm of X. LASTx takes the descriptor and X
    ///   the number. With a number in X nothing is an error: LASTx takes X, X is unchanged
    ///   and the next program line is skipped (p. 177).
    /// * 9: the determinant of X, with the LU decomposition of X in `R` (redimensioned
    ///   `n × n`). An X that is in LU form is used as it is and copied into `R`.
    ///
    /// * 2, 3: the transforms ZP to Z̃ and Z̃ to ZP of X, see
    ///   [`Calculator::matrix_transform`].
    ///
    /// MATRIX 0 and 1 are not handled here and give Error 1.
    ///
    /// # Errors
    ///
    /// [`Error::ImproperMatrixArgument`], [`Error::InsufficientMemory`] and
    /// [`Error::ImproperMath`] as for [`Calculator::matrix_arith`], and
    /// [`Error::ImproperMatrixOperation`] for MATRIX 0 and 1. Nothing changes on an error.
    pub(crate) fn matrix_function(&mut self, f: MatrixFn) -> Result<bool, Error> {
        let r = self.matrices.result();
        match f {
            MatrixFn::Transpose => {
                let x = self.operand_x()?;
                let elements = linalg::transpose(&x.elements, x.rows, x.cols);
                let result = Arith {
                    value: elements,
                    overflow: false,
                };
                self.commit(Outcome::store(
                    x.name,
                    x.cols,
                    x.rows,
                    result,
                    StackEffect::Keep,
                ));
            }
            MatrixFn::TransposeMultiply => {
                let (y, x) = (self.operand_y()?, self.operand_x()?);
                if y.rows != x.rows || r == x.name || r == y.name {
                    return Err(Error::ImproperMatrixArgument);
                }
                self.check_matrix_room(r, y.cols * x.cols)?;
                let result =
                    linalg::transpose_multiply(&y.elements, y.rows, y.cols, &x.elements, x.cols);
                let stack = StackEffect::Binary(Value::Matrix(r));
                self.commit(Outcome::store(r, y.cols, x.cols, result, stack));
            }
            MatrixFn::Residual => {
                let (y, x) = (self.operand_y()?, self.operand_x()?);
                if y.cols != x.rows || r == x.name || r == y.name {
                    return Err(Error::ImproperMatrixArgument);
                }
                let target = self.operand(r);
                if (target.rows, target.cols) != (y.rows, x.cols) {
                    return Err(Error::ImproperMatrixArgument);
                }
                let result = linalg::residual(
                    &target.elements,
                    &y.elements,
                    y.rows,
                    y.cols,
                    &x.elements,
                    x.cols,
                );
                let stack = StackEffect::Binary(Value::Matrix(r));
                self.commit(Outcome::store(r, y.rows, x.cols, result, stack));
            }
            MatrixFn::RowNorm | MatrixFn::FrobeniusNorm => {
                if let Value::Number(x) = self.stack.x_value() {
                    self.stack.unary_result_value(Value::Number(x));
                    return Ok(true);
                }
                let x = self.operand_x()?;
                let norm = if f == MatrixFn::RowNorm {
                    linalg::row_norm(&x.elements, x.rows, x.cols)
                } else {
                    linalg::frobenius_norm(&x.elements)
                };
                self.commit(Outcome {
                    writes: Vec::new(),
                    stack: StackEffect::Unary(Value::Number(norm.value)),
                    overflow: norm.overflow,
                });
            }
            MatrixFn::Determinant => {
                let x = self.operand_x()?;
                if !x.is_square() {
                    return Err(Error::ImproperMatrixArgument);
                }
                self.check_matrix_room(r, x.elements.len())?;
                let lu = decompose(&x);
                let det = linalg::determinant(&lu.elements, &lu.pivots, x.rows);
                self.commit(Outcome {
                    writes: vec![Write {
                        name: r,
                        rows: x.rows,
                        cols: x.cols,
                        elements: lu.elements,
                        lu: Some(lu.pivots),
                    }],
                    stack: StackEffect::Unary(Value::Number(det.value)),
                    overflow: det.overflow || lu.overflow,
                });
            }
            MatrixFn::PartitionedToTilde => self.matrix_transform(ComplexTransform::ZpToTilde)?,
            MatrixFn::TildeToPartitioned => self.matrix_transform(ComplexTransform::TildeToZp)?,
            MatrixFn::ClearAll | MatrixFn::ResetIndices => {
                return Err(Error::ImproperMatrixOperation);
            }
        }
        Ok(false)
    }

    /// Rearranges the complex matrix whose descriptor is in X, in place: Py,x (ZC to
    /// ZP), Cy,x (ZP to ZC), MATRIX 2 (ZP to Z̃) and MATRIX 3 (Z̃ to ZP), pp. 160 to 166.
    ///
    /// The descriptor stays in X, so the display shows the new dimensions. The stack,
    /// LASTx, the result matrix and the imaginary stack do not change (pp. 162 and 164),
    /// and the matrix loses its LU flag and pivot record. Only MATRIX 2 and MATRIX 3
    /// change the number of elements: MATRIX 2 doubles it and MATRIX 3 halves it.
    ///
    /// # Errors
    ///
    /// [`Error::ImproperMatrixArgument`] if X holds a number, if Py,x
    /// or MATRIX 3 meets an odd column count, or if Cy,x or MATRIX 2 meets an odd row
    /// count. [`Error::InsufficientMemory`] if the matrix doubled by MATRIX 2 does not fit
    /// in the pool. Nothing changes on an error.
    pub(crate) fn matrix_transform(&mut self, t: ComplexTransform) -> Result<(), Error> {
        let x = self.operand_x()?;
        let (rows, cols) = (x.rows, x.cols);
        let proper = match t {
            ComplexTransform::ZcToZp | ComplexTransform::TildeToZp => cols % 2 == 0,
            ComplexTransform::ZpToZc | ComplexTransform::ZpToTilde => rows % 2 == 0,
        };
        if !proper {
            return Err(Error::ImproperMatrixArgument);
        }
        let (new_rows, new_cols, elements) = match t {
            ComplexTransform::ZcToZp => (
                2 * rows,
                cols / 2,
                linalg::zc_to_zp(&x.elements, rows, cols),
            ),
            ComplexTransform::ZpToZc => (
                rows / 2,
                2 * cols,
                linalg::zp_to_zc(&x.elements, rows, cols),
            ),
            ComplexTransform::ZpToTilde => {
                (rows, 2 * cols, linalg::zp_to_tilde(&x.elements, rows, cols))
            }
            ComplexTransform::TildeToZp => {
                (rows, cols / 2, linalg::tilde_to_zp(&x.elements, rows, cols))
            }
        };
        self.check_matrix_room(x.name, new_rows * new_cols)?;
        let result = Arith {
            value: elements,
            overflow: false,
        };
        self.commit(Outcome::store(
            x.name,
            new_rows,
            new_cols,
            result,
            StackEffect::Keep,
        ));
        Ok(())
    }
}
