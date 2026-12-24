//! Register, matrix-element and flag addressing: where `STO`, `RCL`, `ISG` and the other
//! instructions with an argument read and write.

use crate::invariant::Invariant;
use crate::math::stats::Sums;
use crate::memory::{self, Slot};
use crate::{
    Calculator, Digit, ElementArg, Error, FlagArg, MatrixName, Real, RegArg, StatFn, Value,
};

/// Where `STO`, `RCL`, `x⇄`, `ISG` and `DSE` read and write: a register or a matrix
/// element whose row and column are known to be inside the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Slot(Slot),
    Element {
        matrix: MatrixName,
        row: usize,
        column: usize,
    },
}

/// The row or column count a DIM takes from a number: the integer part of its absolute
/// value, saturating at `usize::MAX` for 11 or more digits.
fn dimension_count(x: Real) -> usize {
    x.trunc().to_i64().map_or(usize::MAX, |n| {
        usize::try_from(n.unsigned_abs()).unwrap_or(usize::MAX)
    })
}

/// A row or column count as a number.
fn count_to_real(n: usize) -> Real {
    Real::from_scaled(u64::try_from(n).or_invariant(u64::MAX), 0)
}

impl Calculator {
    /// Returns the integer part of |I|, or `u64::MAX` for values of 11 or more digits.
    pub(crate) fn index_magnitude(&self) -> Result<u64, Error> {
        Ok(Real::try_from(self.memory.index_value())?
            .abs()
            .trunc()
            .to_i64()
            .map_or(u64::MAX, i64::unsigned_abs))
    }

    /// Returns the matrix whose descriptor I holds.
    pub(crate) fn index_matrix(&self) -> Result<MatrixName, Error> {
        self.memory
            .index_value()
            .as_matrix()
            .ok_or(Error::ImproperMatrixArgument)
    }

    /// Dimensions matrix `name` to |int Y| rows and |int X| columns.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperMatrixOperation`] if X or Y holds a descriptor and
    /// with [`Error::InsufficientMemory`] if the elements do not fit in the pool.
    pub(crate) fn dimension_matrix(&mut self, name: MatrixName) -> Result<(), Error> {
        let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
        let (rows, cols) = (dimension_count(y), dimension_count(x));
        let len = if rows == 0 || cols == 0 {
            0
        } else {
            rows.saturating_mul(cols)
        };
        self.check_matrix_room(name, len)?;
        self.matrices.dimension(name, rows, cols);
        Ok(())
    }

    /// Pushes the rows of matrix `name`, then its columns: Y and X.
    pub(crate) fn recall_dimensions(&mut self, name: MatrixName) {
        let m = self.matrices.get(name);
        let (rows, cols) = (count_to_real(m.rows()), count_to_real(m.cols()));
        self.stack.push(rows);
        self.stack.push(cols);
    }

    /// The row or column number `value` gives: the absolute value of its integer part, or
    /// `usize::MAX` when that is too large to be a position.
    fn element_number(value: Value) -> Result<usize, Error> {
        let x = Real::try_from(value)?.trunc().abs();
        Ok(x.to_i64()
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(usize::MAX))
    }

    /// Returns the element of `matrix` at `row` and `column`, counted from 1.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperRegister`] if the matrix has no such element and with
    /// [`Error::ImproperMatrixOperation`] if `row` or `column` is a descriptor. If both
    /// apply, a row or column of 0 or a column of 100 or more is `ImproperRegister`, and
    /// any other number is `ImproperMatrixOperation`.
    fn element(&self, matrix: MatrixName, row: Value, column: Value) -> Result<Place, Error> {
        let (row, column) = (Self::element_number(row), Self::element_number(column));
        // The order of these checks is that of the original firmware.
        if row == Ok(0) || column.is_ok_and(|c| c == 0 || c >= 100) {
            return Err(Error::ImproperRegister);
        }
        let (row, column) = (row?, column?);
        match self.matrices.get(matrix).get(row, column) {
            Some(_) => Ok(Place::Element {
                matrix,
                row,
                column,
            }),
            None => Err(Error::ImproperRegister),
        }
    }

    /// The element of `matrix` at the row in R0 and the column in R1.
    ///
    /// # Errors
    ///
    /// Fails as [`Calculator::element`] does.
    fn element_by_registers(&self, matrix: MatrixName) -> Result<Place, Error> {
        let row = self.memory.read(Slot::Number(0))?;
        let column = self.memory.read(Slot::Number(1))?;
        self.element(matrix, row, column)
    }

    /// The element `arg` names at the row in Y and the column in X.
    ///
    /// For `(i)` with a number in I there is no matrix: the place is the register (i)
    /// names, as for `STO (i)` and `RCL (i)`, and the row in Y and the column in X are
    /// ignored, even if they hold descriptors (hardware checks 25 to 25c and 54).
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperMatrixOperation`] if a matrix is named, by `arg` or by
    /// a descriptor in I, and X or Y holds a descriptor. Fails with
    /// [`Error::ImproperRegister`] if the matrix has no such element or, for a number in
    /// I, |I| is above 65.
    pub(crate) fn element_by_stack(&self, arg: ElementArg) -> Result<Place, Error> {
        let matrix = match arg {
            ElementArg::Matrix(name) => name,
            ElementArg::Indirect => match self.memory.index_value() {
                Value::Matrix(name) => name,
                Value::Number(_) => return self.resolve(RegArg::Indirect),
            },
        };
        self.element(matrix, self.stack.y_value(), self.stack.x_value())
    }

    /// The register or matrix element that `arg` names. For `(i)` with a number in I this
    /// is the register whose number is |integer part of I|; with a descriptor in I it is
    /// the element of that matrix at row R0 and column R1.
    ///
    /// Whether the register is allocated is checked when it is read or written.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperRegister`] if |I| is above 65 or the matrix has no
    /// element at R0 and R1, and with [`Error::ImproperMatrixOperation`] if R0 or R1
    /// holds a descriptor.
    pub(crate) fn resolve(&self, arg: RegArg) -> Result<Place, Error> {
        match arg {
            RegArg::Direct(reg) => Ok(Place::Slot(reg.into())),
            RegArg::Matrix(name) => self.element_by_registers(name),
            RegArg::Indirect => match self.memory.index_value() {
                Value::Matrix(name) => self.element_by_registers(name),
                Value::Number(_) => u8::try_from(self.index_magnitude()?)
                    .ok()
                    .filter(|&n| n <= memory::MAX_HIGHEST)
                    .map(|n| Place::Slot(Slot::Number(n)))
                    .ok_or(Error::ImproperRegister),
            },
        }
    }

    /// The value at `place`.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperRegister`] for a register above the highest allocated
    /// one.
    pub(crate) fn read_place(&self, place: Place) -> Result<Value, Error> {
        match place {
            Place::Slot(slot) => self.memory.read(slot),
            Place::Element {
                matrix,
                row,
                column,
            } => self
                .matrices
                .get(matrix)
                .get(row, column)
                .map(Value::Number)
                .ok_or(Error::ImproperRegister),
        }
    }

    /// Stores `value` at `place`.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperRegister`] for a register above the highest allocated
    /// one, and with [`Error::ImproperMatrixOperation`] for a descriptor stored in a
    /// matrix element, which holds numbers only.
    pub(crate) fn write_place(&mut self, place: Place, value: Value) -> Result<(), Error> {
        match place {
            Place::Slot(slot) => self.memory.write(slot, value),
            Place::Element {
                matrix,
                row,
                column,
            } => {
                if self
                    .matrices
                    .set_element(matrix, row, column, Real::try_from(value)?)
                {
                    Ok(())
                } else {
                    Err(Error::ImproperRegister)
                }
            }
        }
    }

    /// `x` with its magnitude raised by 1 and its sign and fraction kept: 1.5 gives 2.5
    /// and -1.5 gives -2.5.
    fn step_away_from_zero(x: Real) -> Real {
        let one = Real::ONE;
        if x.is_negative() {
            x.minus(one).value
        } else {
            x.plus(one).value
        }
    }

    /// `x` with its integer part replaced by 1 and its fraction kept: 3.5 gives 1.5 and
    /// -3.5 gives -1.5. A whole number gives +1, even a negative one.
    fn restart_count(x: Real) -> Real {
        let one = Real::ONE;
        let fraction = x.abs().fract();
        if fraction.is_zero() {
            return one;
        }
        let restarted = one.plus(fraction).value;
        if x.is_negative() {
            -restarted
        } else {
            restarted
        }
    }

    /// Moves R0 and R1 to the element after the one at `place`, in row order, as the
    /// "User" forms of STO and RCL do, and returns whether they wrapped back to 1 and 1
    /// after the last element. Does nothing for a place that is not a matrix element.
    ///
    /// The register that moves is raised by 1 in magnitude, so it keeps its sign and its
    /// fraction (R1 = -1.5 becomes -2.5), and a column that wraps to the next row is set
    /// to 1 with its fraction kept (see `restart_count`), as are both registers after the
    /// last element; the register that does not move is left as it is (measured on the
    /// HP-15C ROM in a simulator).
    pub(crate) fn advance_indices(&mut self, place: Place) -> Result<bool, Error> {
        let Place::Element {
            matrix,
            row,
            column,
        } = place
        else {
            return Ok(false);
        };
        let m = self.matrices.get(matrix);
        let (rows, cols) = (m.rows(), m.cols());
        let row_register = Real::try_from(self.memory.read(Slot::Number(0))?)?;
        let column_register = Real::try_from(self.memory.read(Slot::Number(1))?)?;
        let (next_row, next_column, wrapped) = if column < cols {
            (
                row_register,
                Self::step_away_from_zero(column_register),
                false,
            )
        } else if row < rows {
            (
                Self::step_away_from_zero(row_register),
                Self::restart_count(column_register),
                false,
            )
        } else {
            (
                Self::restart_count(row_register),
                Self::restart_count(column_register),
                true,
            )
        };
        self.memory.write(Slot::Number(0), next_row.into())?;
        self.memory.write(Slot::Number(1), next_column.into())?;
        Ok(wrapped)
    }

    /// The flag number `arg` names: 0 to 9, or |integer part of I| for `I`.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperFlag`] if |I| is above 9, and with
    /// [`Error::ImproperMatrixOperation`] if I holds a matrix descriptor.
    pub(crate) fn flag_number(&self, arg: FlagArg) -> Result<Digit, Error> {
        match arg {
            FlagArg::Number(n) => Ok(n),
            FlagArg::Indirect => u8::try_from(self.index_magnitude()?)
                .ok()
                .and_then(Digit::new)
                .ok_or(Error::ImproperFlag),
        }
    }

    /// Whether the flag `arg` names is set. The `F?` test a program uses to decide
    /// whether to skip the next line.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperFlag`] if `I` holds a flag number above 9, and with
    /// [`Error::ImproperMatrixOperation`] if it holds a matrix descriptor.
    pub(crate) fn flag_is_set(&self, arg: FlagArg) -> Result<bool, Error> {
        Ok(self.flags.get(self.flag_number(arg)?))
    }

    /// Runs ISG (`increment`) or DSE on the control number in a register and returns the
    /// skip condition: for ISG the new counter is above the limit, for DSE it is at or
    /// below it.
    ///
    /// The control number is `±nnnnn.xxxyy`: counter `nnnnn`, limit `xxx` and step `yy`
    /// (0 means 1). The counter moves by the step, and the register keeps the fractional
    /// digits, with the sign of the new counter. Nothing changes on error.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one, `(i)` points above 65, or the matrix element at R0 and R1 does not
    /// exist, and with [`Error::ImproperMatrixOperation`] if the register holds a matrix
    /// descriptor or R0 or R1 does.
    pub(crate) fn loop_step(&mut self, reg: RegArg, increment: bool) -> Result<bool, Error> {
        let place = self.resolve(reg)?;
        let control = Real::try_from(self.read_place(place)?)?;
        let counter = control.trunc();
        let fraction = control.abs().fract();
        // The first five digits after the point as an integer, from 0 to 99999. Later
        // digits are kept in the register but do not affect the limit or the step. The
        // fraction is below 1 and the product is exact, so `to_i64` cannot fail.
        let digits = fraction
            .times(Real::from(100_000_u32))
            .value
            .trunc()
            .to_i64()
            .map(i64::unsigned_abs)
            .ok_or(Error::ImproperMath)?;
        let limit = Real::from_scaled(digits / 100, 0);
        let step = Real::from_scaled((digits % 100).max(1), 0);
        let counter = if increment {
            counter.plus(step).value
        } else {
            counter.minus(step).value
        };
        let new = if counter.is_negative() {
            counter.minus(fraction).value
        } else {
            counter.plus(fraction).value
        };
        self.write_place(place, new.into())?;
        Ok(if increment {
            counter > limit
        } else {
            counter <= limit
        })
    }

    /// Runs a statistics operation on R2 to R7. On error nothing has changed.
    ///
    /// # Errors
    ///
    /// Besides the errors of the operation, fails with [`Error::ImproperMatrixOperation`]
    /// if a register or stack register it uses as a number holds a matrix descriptor.
    /// CLEAR Σ uses none, so it works whatever R2 to R7 hold.
    pub(crate) fn statistics(&mut self, op: StatFn) -> Result<(), Error> {
        if op == StatFn::Clear {
            self.memory
                .set_statistics([Real::ZERO; memory::STAT_COUNT])?;
            self.stack.clear_stack();
            return Ok(());
        }
        let sums = Sums::from_array(self.memory.statistics()?);
        match op {
            StatFn::Add | StatFn::Remove => {
                let (x, y) = (self.stack.number_x()?, self.stack.number_y()?);
                let out = if op == StatFn::Add {
                    sums.add(x, y)
                } else {
                    sums.remove(x, y)
                };
                let sums = self.checked(out);
                self.memory.set_statistics(sums.to_array())?;
                self.stack.sigma_result(sums.n);
            }
            StatFn::Clear => {}
            StatFn::Mean | StatFn::StdDev | StatFn::LinearRegression => {
                let out = match op {
                    StatFn::Mean => sums.mean()?,
                    StatFn::StdDev => sums.std_dev()?,
                    _ => sums.regression()?,
                };
                // The first value of the pair ends in X, the second in Y.
                let (first, second) = self.checked(out);
                self.stack.push(second);
                self.stack.push(first);
            }
            StatFn::Recall => {
                let [_, sum_x, _, sum_y, _, _] = sums.to_array();
                self.stack.push(sum_y);
                self.stack.push(sum_x);
            }
            StatFn::Estimate => {
                let out = sums.estimate(self.stack.number_x()?)?;
                let (yhat, r) = self.checked(out);
                self.stack.estimate_result(yhat, r);
            }
        }
        Ok(())
    }
}
