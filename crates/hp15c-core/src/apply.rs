//! Instruction execution: `Calculator::apply` and the helpers that run one instruction.

use crate::display::DigitCount;
use crate::entry::Entry;
use crate::flags;
use crate::keyboard::Overlay;
use crate::math::{
    self,
    integrate::{MAX_DIGITS, MIN_DIGITS},
};
use crate::matrix_ops::ComplexTransform;
use crate::memory::{PoolUsage, Slot};
use crate::storage::Place;
use crate::{
    Arith, ArithOp, Calculator, Digit, DimArg, DyadicFn, Error, FormatArg, LiftEffect, MatrixFn,
    MatrixName, MonadicFn, Notation, Op, Real, Test, Value,
};

impl Calculator {
    /// Runs one op and then sets the stack-lift flag as [`Op::lift_effect`] says.
    ///
    /// Returns whether a program should skip its next line: a test that is false,
    /// ISG or DSE meeting their condition, a "User" STO or RCL of a matrix element that
    /// wraps R0 and R1 back to 1, or MATRIX 7 or 8 with a number in X. The branching ops,
    /// `R/S` and `PSE` do nothing here; [`Calculator::press_op`] and the executor act on
    /// them.
    ///
    /// While a number is still being keyed in after the op, the flag is left as it is.
    /// On error, only the entry state and flag 9 (if the ended entry overflowed) have
    /// changed.
    pub(crate) fn execute(&mut self, op: Op) -> Result<bool, Error> {
        if self.program_mode && op != Op::ProgramMode {
            return self.edit_program(op).map(|()| false);
        }
        let lift_before = self.stack.lift_enabled();
        if op.terminates_entry() {
            self.end_entry();
        }
        let skip = self.apply(op)?;
        if self.entry.is_none() {
            let effect = op.lift_effect();
            let lift = match effect {
                LiftEffect::Enable => true,
                LiftEffect::Disable => false,
                LiftEffect::Neutral => lift_before,
            };
            self.stack.set_lift(lift);
            // The next new number zeroes imaginary X after any nonneutral operation
            // except `←` and CLx, which cancel that (Owner's Handbook pp. 124-128).
            match op {
                Op::Backspace | Op::ClearX => self.stack.set_clear_imaginary(false),
                _ if effect != LiftEffect::Neutral => self.stack.set_clear_imaginary(true),
                _ => {}
            }
        }
        Ok(skip)
    }

    /// Turns complex mode on: sets flag 8 and creates the imaginary stack with every
    /// register zero. Does nothing if complex mode is already on.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::InsufficientMemory`] if the 5 registers of the complex stack
    /// are not free in the pool. Nothing changes in that case.
    fn enter_complex(&mut self) -> Result<(), Error> {
        if self.flags.complex() {
            return Ok(());
        }
        PoolUsage {
            complex: true,
            ..self.pool()
        }
        .check()?;
        self.flags.put(flags::COMPLEX, true)?;
        self.stack.create_imaginary();
        Ok(())
    }

    /// Returns what draws on the register pool now.
    pub(crate) fn pool(&self) -> PoolUsage {
        PoolUsage {
            highest_data_register: self.memory.highest(),
            program_registers: self.program.registers(),
            complex: self.flags.complex(),
            matrix_elements: self.matrices.count(),
            iteration_registers: self.iteration_registers(),
        }
    }

    /// Fails unless matrix `name` can have `len` elements in the pool, in place of those it
    /// has.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::InsufficientMemory`] (Error 10) if it cannot.
    pub(crate) fn check_matrix_room(&self, name: MatrixName, len: usize) -> Result<(), Error> {
        PoolUsage {
            matrix_elements: self.matrices.count_with(name, len),
            ..self.pool()
        }
        .check()
    }

    /// Selects FIX, SCI or ENG with the digit count `notation` holds, which ∫ then uses
    /// as its digit count too.
    fn set_notation(&mut self, notation: Notation) {
        self.digits = DigitCount::new(i8::from(notation.digits));
        self.notation = notation;
    }

    /// Sets or clears flag `n`. Flag 8 also turns complex mode on or off; see
    /// [`Calculator::enter_complex`], whose error this returns.
    fn put_flag(&mut self, n: u8, value: bool) -> Result<(), Error> {
        match (n == flags::COMPLEX, value) {
            (true, true) => self.enter_complex(),
            (true, false) => {
                self.stack.discard_imaginary();
                self.flags.put(n, false)
            }
            (false, _) => self.flags.put(n, value),
        }
    }

    /// Ends the number being keyed in, setting flag 9 if it overflowed.
    pub(crate) fn end_entry(&mut self) {
        if let Some(entry) = self.entry.take()
            && entry.value_checked().overflow
        {
            self.flags.set_overflow(true);
        }
    }

    /// Performs the effect of an op on the stack, registers, flags and settings.
    ///
    /// Apart from [`Stack::push`](crate::stack::Stack::push) enabling stack lift when it
    /// puts a number in X, it leaves the lift flag to [`Calculator::execute`], which sets
    /// it from [`Op::lift_effect`].
    ///
    /// Each category of op runs in its own `apply_*` helper. Only storage, program and
    /// matrix ops can ask to skip a line.
    fn apply(&mut self, op: Op) -> Result<bool, Error> {
        match op {
            Op::Digit(_) | Op::DecimalPoint | Op::Eex | Op::Chs | Op::Backspace | Op::Enter => {
                self.apply_entry(op).map(|()| false)
            }
            Op::SwapXY | Op::RollDown | Op::RollUp | Op::ClearX | Op::LastX => {
                self.apply_stack(op);
                Ok(false)
            }
            Op::Sto(_)
            | Op::StoUser(_)
            | Op::StoArith(..)
            | Op::Rcl(_)
            | Op::RclUser(_)
            | Op::StoRowCol(_)
            | Op::RclRowCol(_)
            | Op::RclArith(..)
            | Op::Exchange(_)
            | Op::Isg(_)
            | Op::Dse(_)
            | Op::Dim(_)
            | Op::RclDim(_)
            | Op::ClearReg
            | Op::Stat(_) => self.apply_storage(op),
            Op::Arith(_)
            | Op::Monadic(_)
            | Op::Dyadic(_)
            | Op::Percent
            | Op::DeltaPercent
            | Op::ToPolar
            | Op::ToRect
            | Op::Pi
            | Op::Random
            | Op::StoRandom
            | Op::RclRandom => self.apply_math(op).map(|()| false),
            Op::Format(..)
            | Op::SetAngle(_)
            | Op::SetFlag(_)
            | Op::ClearFlag(_)
            | Op::ClearPrefix => self.apply_settings(op).map(|()| false),
            Op::Label(_)
            | Op::Gto(_)
            | Op::Gsb(_)
            | Op::Solve(_)
            | Op::Integrate(_)
            | Op::Rtn
            | Op::RunStop
            | Op::Pause
            | Op::SingleStep
            | Op::ProgramMode
            | Op::ClearProgram
            | Op::Test(_)
            | Op::TestFlag(_) => self.apply_program(op),
            Op::GtoLine(_) | Op::BackStep | Op::MemoryStatus | Op::UserMode => {
                self.apply_common(op).map(|()| false)
            }
            Op::MakeComplex | Op::SwapReIm | Op::ShowImaginary => {
                self.apply_complex(op).map(|()| false)
            }
            Op::RclMatrix(_)
            | Op::StoMatrix(_)
            | Op::SetResult(_)
            | Op::StoResult
            | Op::RclResult
            | Op::Matrix(_) => self.apply_matrix(op),
        }
    }

    /// Runs the ops that key a number in or edit it: digits, `.`, `EEX`, `CHS`, `←` and
    /// `ENTER`. Other ops do nothing here.
    fn apply_entry(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::Digit(d) => self.edit_entry(|e| e.digit(d)),
            Op::DecimalPoint => self.edit_entry(Entry::point),
            Op::Eex => self.edit_entry(Entry::eex),
            Op::Chs => match self.entry.take() {
                Some(mut entry) => {
                    entry.change_sign();
                    self.stack.set_x(entry.value());
                    self.entry = Some(entry);
                }
                None => match self.stack.x_value() {
                    Value::Number(x) => self.stack.set_x(-x),
                    Value::Matrix(_) => self.matrix_negate()?,
                },
            },
            Op::Backspace => match self.entry.take() {
                Some(mut entry) => {
                    if entry.backspace() {
                        self.stack.set_x(entry.value());
                        self.entry = Some(entry);
                    } else {
                        self.stack.clear_x();
                    }
                }
                None => self.stack.clear_x(),
            },
            Op::Enter => self.stack.enter(),
            _ => {}
        }
        Ok(())
    }

    /// Runs the stack ops: `x⇄y`, `R↓`, `R↑`, `CLx` and `LASTx`. Other ops do nothing
    /// here.
    fn apply_stack(&mut self, op: Op) {
        match op {
            Op::SwapXY => self.stack.swap_xy(),
            Op::RollDown => self.stack.roll_down(),
            Op::RollUp => self.stack.roll_up(),
            Op::ClearX => self.stack.clear_x(),
            Op::LastX => self.stack.recall_last_x(),
            _ => {}
        }
    }

    /// Runs the ops that read or write registers and matrix elements: `STO`, `RCL` and
    /// their forms, `x⇄`, `ISG`, `DSE`, `DIM`, `RCL DIM`, `CLEAR REG` and the statistics.
    /// Returns whether a program should skip its next line. Other ops do nothing here.
    fn apply_storage(&mut self, op: Op) -> Result<bool, Error> {
        let mut skip = false;
        match op {
            Op::Sto(reg) => {
                let place = self.resolve(reg)?;
                self.write_place(place, self.stack.x_value())?;
            }
            Op::StoUser(arg) => {
                let place = self.resolve(arg.into())?;
                self.write_place(place, self.stack.x_value())?;
                skip = self.advance_indices(place)?;
            }
            Op::StoArith(a, reg) => {
                let place = self.resolve(reg)?;
                let stored = Real::try_from(self.read_place(place)?)?;
                let result = self.arith(a, stored, self.stack.number_x()?)?;
                self.write_place(place, result.into())?;
            }
            Op::Rcl(reg) => {
                let place = self.resolve(reg)?;
                let value = self.read_place(place)?;
                self.stack.push_value(value);
            }
            Op::RclUser(arg) => {
                let place = self.resolve(arg.into())?;
                let value = self.read_place(place)?;
                self.stack.push_value(value);
                skip = self.advance_indices(place)?;
            }
            Op::StoRowCol(arg) => {
                let place = self.element_by_stack(arg)?;
                // A register takes the value as it is, a descriptor included; an element
                // takes a number.
                let value = match place {
                    Place::Slot(_) => self.stack.z_value(),
                    Place::Element { .. } => Value::Number(Real::try_from(self.stack.z_value())?),
                };
                self.write_place(place, value)?;
                self.stack.drop_two();
            }
            Op::RclRowCol(arg) => {
                let place = self.element_by_stack(arg)?;
                let value = self.read_place(place)?;
                self.stack.replace_pair(value);
            }
            Op::RclArith(a, reg) => {
                let place = self.resolve(reg)?;
                let recalled = Real::try_from(self.read_place(place)?)?;
                let result = self.arith(a, self.stack.number_x()?, recalled)?;
                // Recall arithmetic does not save X in LASTx (measured on an original
                // HP-15C, issue 11).
                self.stack.set_x_value(Value::Number(result));
            }
            Op::Exchange(reg) => {
                let place = self.resolve(reg)?;
                let value = self.read_place(place)?;
                self.write_place(place, self.stack.x_value())?;
                self.stack.set_x_value(value);
            }
            Op::Isg(reg) => skip = self.loop_step(reg, true)?,
            Op::Dse(reg) => skip = self.loop_step(reg, false)?,
            Op::Dim(DimArg::Registers) => {
                let x = self.stack.number_x()?.trunc();
                let dd = if x.is_negative() || x.is_zero() {
                    1
                } else {
                    x.to_i64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or(Error::InsufficientMemory)?
                };
                PoolUsage {
                    highest_data_register: dd,
                    ..self.pool()
                }
                .check()?;
                self.memory.resize(dd)?;
            }
            Op::RclDim(DimArg::Registers) => {
                let dd = Real::from(self.memory.highest());
                self.stack.push(dd);
            }
            Op::Dim(DimArg::Matrix(name)) => self.dimension_matrix(name)?,
            Op::Dim(DimArg::Indirect) => {
                let name = self.index_matrix()?;
                self.dimension_matrix(name)?;
            }
            Op::RclDim(DimArg::Matrix(name)) => self.recall_dimensions(name),
            Op::RclDim(DimArg::Indirect) => {
                let name = self.index_matrix()?;
                self.recall_dimensions(name);
            }
            Op::ClearReg => {
                self.memory.clear();
            }
            Op::Stat(s) => self.statistics(s)?,
            _ => {}
        }
        Ok(skip)
    }

    /// Runs the arithmetic and function ops: `+ − × ÷`, the one- and two-number functions,
    /// `%`, `Δ%`, `→P`, `→R`, `π`, `RAN#` and its seed. Other ops do nothing here.
    ///
    /// A matrix in X or Y sends `+ − × ÷`, `1/x`, `Py,x` and `Cy,x` to the matrix
    /// operations, and complex mode sends the functions that have a complex form to
    /// the complex functions.
    fn apply_math(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::Arith(a)
                if self.stack.y_value().as_matrix().is_some()
                    || self.stack.x_value().as_matrix().is_some() =>
            {
                self.matrix_arith(a)?;
            }
            Op::Arith(a) => {
                let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
                if let Some((y, x)) = self.complex_pair() {
                    let result = math::complex::arith(a, y, x)?;
                    self.complex_binary(result);
                } else {
                    let result = self.arith(a, y, x)?;
                    self.stack.binary_result(result);
                }
            }
            Op::Monadic(MonadicFn::Reciprocal) if self.stack.x_value().as_matrix().is_some() => {
                self.matrix_reciprocal()?;
            }
            Op::Dyadic(DyadicFn::Permutations) if self.stack.x_value().as_matrix().is_some() => {
                self.matrix_transform(ComplexTransform::ZcToZp)?;
            }
            Op::Dyadic(DyadicFn::Combinations) if self.stack.x_value().as_matrix().is_some() => {
                self.matrix_transform(ComplexTransform::ZpToZc)?;
            }
            Op::Monadic(f) => {
                let real_x = self.stack.number_x()?;
                if let Some((_, x)) = self.complex_pair()
                    && let Some(result) = math::complex::monadic(f, x)
                {
                    self.complex_unary(result?);
                } else {
                    let result = math::monadic(f, real_x, self.angle, self.notation)?;
                    let value = self.checked(result);
                    self.stack.unary_result(value);
                }
            }
            Op::Dyadic(f) => {
                let (real_y, real_x) = (self.stack.number_y()?, self.stack.number_x()?);
                if let Some((y, x)) = self.complex_pair()
                    && let Some(result) = math::complex::dyadic(f, y, x)
                {
                    self.complex_binary(result?);
                } else {
                    let result = math::dyadic(f, real_y, real_x)?;
                    let value = self.checked(result);
                    self.stack.binary_result(value);
                }
            }
            Op::Percent => {
                let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
                let result = math::sci::percent(y, x);
                let value = self.checked(result);
                self.stack.unary_result(value);
            }
            Op::DeltaPercent => {
                let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
                let result = math::sci::percent_change(y, x)?;
                let value = self.checked(result);
                self.stack.unary_result(value);
            }
            Op::ToPolar | Op::ToRect if self.flags.complex() => {
                let z = math::complex::Complex::new(self.stack.number_x()?, self.imaginary_x());
                let result = if op == Op::ToPolar {
                    math::complex::to_polar(z, self.angle)
                        .map(|(r, theta)| math::complex::Complex::new(r, theta))
                } else {
                    math::complex::to_rect(z, self.angle)
                };
                self.complex_unary(result);
            }
            Op::ToPolar => {
                let (x, y) = (self.stack.number_x()?, self.stack.number_y()?);
                let polar = math::conv::to_polar(x, y, self.angle);
                let (r, theta) = self.checked(polar);
                self.stack.pair_result(r, theta);
            }
            Op::ToRect => {
                let (r, theta) = (self.stack.number_x()?, self.stack.number_y()?);
                let rect = math::conv::to_rect(r, theta, self.angle);
                let (x, y) = self.checked(rect);
                self.stack.pair_result(x, y);
            }
            Op::Pi => self.stack.push(math::sci::PI),
            Op::Random => {
                let value = self.rng.next_value();
                self.stack.push(value);
            }
            Op::StoRandom => self.rng.reseed(self.stack.number_x()?),
            Op::RclRandom => self.stack.push(self.rng.current()),
            _ => {}
        }
        Ok(())
    }

    /// Finishes a one-number complex function: flag 9 is set if `result` overflowed, and
    /// X and imaginary X take its parts.
    fn complex_unary(&mut self, result: Arith<math::complex::Complex>) {
        let z = self.checked(result);
        self.stack.complex_unary_result(z.re, z.im);
    }

    /// Finishes a two-number complex function: flag 9 is set if `result` overflowed, and
    /// X and imaginary X take its parts while both stacks drop.
    fn complex_binary(&mut self, result: Arith<math::complex::Complex>) {
        let z = self.checked(result);
        self.stack.complex_binary_result(z.re, z.im);
    }

    /// Runs the ops that change a setting: `FIX`, `SCI`, `ENG`, `DEG`, `RAD`, `GRAD`,
    /// `SF`, `CF` and `CLEAR PREFIX`. Other ops do nothing here.
    fn apply_settings(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::ClearPrefix => {
                if !self.program_mode {
                    self.overlay = Overlay::Mantissa;
                }
            }
            Op::SetFlag(flag) => {
                let n = self.flag_number(flag)?;
                self.put_flag(n, true)?;
            }
            Op::ClearFlag(flag) => {
                let n = self.flag_number(flag)?;
                self.put_flag(n, false)?;
            }
            Op::Format(kind, FormatArg::Number(digits)) => {
                self.set_notation(Notation { kind, digits });
            }
            Op::Format(kind, FormatArg::Indirect) => {
                let i = Real::try_from(self.memory.index_value())?.trunc();
                // Below 0 the display shows 0 digits, but ∫ counts down to -6 (p. 247).
                let signed = if i.is_negative() {
                    (-i).to_i64()
                        .and_then(|n| i8::try_from(n.min(6)).ok())
                        .map_or(MIN_DIGITS, |n| -n)
                } else {
                    i.to_i64()
                        .and_then(|n| i8::try_from(n.min(9)).ok())
                        .unwrap_or(MAX_DIGITS)
                };
                self.digits = DigitCount::new(signed);
                let digits = Digit::saturating(u8::try_from(signed).unwrap_or(0));
                self.notation = Notation { kind, digits };
            }
            Op::SetAngle(mode) => self.angle = mode,
            _ => {}
        }
        Ok(())
    }

    /// Runs the program-related ops that act in Run mode: `P/R`, `CLEAR PRGM` and the
    /// tests, which return whether a program should skip its next line. The branching
    /// ops, stopping and pausing do nothing here, because [`Calculator::press_op`] and
    /// the executor perform them. Other ops do nothing either.
    fn apply_program(&mut self, op: Op) -> Result<bool, Error> {
        let mut skip = false;
        match op {
            Op::ProgramMode => self.program_mode = !self.program_mode,
            Op::ClearProgram => {
                self.program.rewind();
                self.clear_returns();
            }
            Op::TestFlag(flag) => skip = !self.flag_is_set(flag)?,
            Op::Test(test) => skip = !self.test_holds(test)?,
            // Branching, stopping and pausing are done by `press_op` and the executor.
            _ => {}
        }
        Ok(skip)
    }

    /// Runs the ops that act the same in Run mode and in program mode: `GTO CHS nnn`,
    /// `BST`, `MEM` and `USER`. Other ops do nothing here.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperLine`] if `GTO CHS nnn` names a line that does not
    /// exist.
    fn apply_common(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::GtoLine(n) => {
                self.program.go_to(usize::from(n.get()))?;
                self.clear_returns();
            }
            Op::BackStep => self.program.step_back(),
            Op::MemoryStatus => self.overlay = Overlay::Memory,
            Op::UserMode => self.parser.toggle_user(),
            _ => {}
        }
        Ok(())
    }

    /// Runs the complex-mode ops: making a complex number from X and Y, `Re⇄Im` and
    /// `f (i)`. Other ops do nothing here.
    fn apply_complex(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::MakeComplex => {
                self.stack.number_y()?;
                self.stack.number_x()?;
                self.enter_complex()?;
                self.stack.combine_xy();
            }
            Op::SwapReIm => {
                self.stack.number_x()?;
                self.enter_complex()?;
                self.stack.swap_real_imaginary();
            }
            Op::ShowImaginary => {
                if !self.flags.complex() {
                    return Err(Error::ImproperRegister);
                }
                self.overlay = Overlay::Imaginary;
            }
            _ => {}
        }
        Ok(())
    }

    /// Runs the ops that name a matrix: `RCL` and `STO` of a descriptor, `RESULT` and the
    /// `MATRIX` functions. Returns whether a program should skip its next line, which
    /// `MATRIX 7` and `MATRIX 8` can ask for. Other ops do nothing here.
    fn apply_matrix(&mut self, op: Op) -> Result<bool, Error> {
        let mut skip = false;
        match op {
            Op::RclMatrix(name) => self.stack.push_value(Value::Matrix(name)),
            Op::StoMatrix(name) => match self.stack.x_value() {
                Value::Matrix(source) => {
                    let len = self.matrices.get(source).len();
                    self.check_matrix_room(name, len)?;
                    self.matrices.copy(source, name);
                }
                Value::Number(x) => self.matrices.fill(name, x),
            },
            Op::SetResult(name) => self.matrices.set_result(name),
            Op::StoResult => {
                let name = self
                    .stack
                    .x_value()
                    .as_matrix()
                    .ok_or(Error::ImproperMatrixArgument)?;
                self.matrices.set_result(name);
            }
            Op::RclResult => self.stack.push_value(Value::Matrix(self.matrices.result())),
            Op::Matrix(MatrixFn::ClearAll) => self.matrices.clear_all(),
            Op::Matrix(MatrixFn::ResetIndices) => {
                self.memory.write(Slot::Number(0), Real::ONE.into())?;
                self.memory.write(Slot::Number(1), Real::ONE.into())?;
            }
            // MATRIX 2 to 9 are in `matrix_ops`.
            Op::Matrix(f) => skip = self.matrix_function(f)?,
            _ => {}
        }
        Ok(skip)
    }

    /// Handles an op in program mode: records a programmable one as a new line after the
    /// current line, and runs the editing keys. Neither the stack, the registers, the
    /// flags nor the stack-lift flag change. Changing a line, or moving with
    /// `GTO CHS nnn`, empties the return stack and drops a SOLVE or ∫ in progress. On error
    /// nothing has changed.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperLine`] if the line does not fit in the free pool
    /// registers, or if `GTO CHS nnn` names a line that does not exist.
    fn edit_program(&mut self, op: Op) -> Result<(), Error> {
        match op {
            Op::Backspace => {
                self.program.delete();
                self.clear_returns();
            }
            Op::SingleStep => self.program.step_forward(),
            Op::GtoLine(_) | Op::BackStep | Op::MemoryStatus | Op::UserMode => {
                self.apply_common(op)?;
            }
            Op::ClearProgram => {
                self.program.clear();
                self.clear_returns();
            }
            op if op.is_programmable() => {
                // The edit drops a SOLVE or ∫ in progress, so its registers do not count.
                let pool = PoolUsage {
                    program_registers: self.program.registers_with(usize::from(op.bytes())),
                    iteration_registers: 0,
                    ..self.pool()
                };
                if pool.free().is_none() {
                    return Err(Error::ImproperLine);
                }
                self.program.insert(op);
                self.clear_returns();
            }
            _ => {}
        }
        Ok(())
    }

    /// Imaginary X, or zero outside complex mode.
    fn imaginary_x(&self) -> Real {
        self.stack.imaginary().map_or(Real::ZERO, |i| i.x())
    }

    /// `(Y, X)` as complex numbers, or `None` outside complex mode.
    fn complex_pair(&self) -> Option<(math::complex::Complex, math::complex::Complex)> {
        let i = self.stack.imaginary()?;
        Some((
            math::complex::Complex::new(self.stack.y(), i.y()),
            math::complex::Complex::new(self.stack.x(), i.x()),
        ))
    }

    /// Whether a conditional test holds. In complex mode `x=0`, `x≠0`, `x=y` and `x≠y`
    /// compare the complex numbers (Owner's Handbook p. 132); every other test compares
    /// the real parts.
    ///
    /// Matrix descriptors follow p. 174: a descriptor in X is never zero, and in `x=y` and
    /// `x≠y` two descriptors are equal when they name the same matrix, while a descriptor
    /// and a number are never equal. Any other test fails if it meets a descriptor in the
    /// registers it compares: X for the tests against 0, X and Y for the others.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperMatrixOperation`] as described above.
    fn test_holds(&self, test: Test) -> Result<bool, Error> {
        let (xv, yv) = (self.stack.x_value(), self.stack.y_value());
        let descriptor = xv.as_matrix().is_some();
        match test {
            Test::XEqZero if descriptor => return Ok(false),
            Test::XNeZero if descriptor => return Ok(true),
            Test::XEqY | Test::XNeY if descriptor || yv.as_matrix().is_some() => {
                return Ok((xv == yv) == (test == Test::XEqY));
            }
            _ => {}
        }
        let x = Real::try_from(xv)?;
        let compares_y = matches!(
            test,
            Test::XLeY | Test::XEqY | Test::XNeY | Test::XGtY | Test::XLtY | Test::XGeY
        );
        let y = if compares_y {
            Real::try_from(yv)?
        } else {
            Real::ZERO
        };
        let Some(i) = self.stack.imaginary() else {
            return Ok(test.holds(x, y));
        };
        let (ix, iy) = (i.x(), i.y());
        Ok(match test {
            Test::XEqZero => x.is_zero() && ix.is_zero(),
            Test::XNeZero => !(x.is_zero() && ix.is_zero()),
            Test::XEqY => x == y && ix == iy,
            Test::XNeY => !(x == y && ix == iy),
            _ => test.holds(x, y),
        })
    }

    /// Returns the value of `result`, setting flag 9 if it overflowed.
    pub(crate) fn checked<T>(&mut self, result: Arith<T>) -> T {
        if result.overflow {
            self.flags.set_overflow(true);
        }
        result.value
    }

    /// Applies an edit to the number being keyed in, starting a new entry (with stack
    /// lift) if there is none, and mirrors the typed value into X.
    fn edit_entry(&mut self, edit: impl FnOnce(&mut Entry)) {
        let mut entry = match self.entry.take() {
            Some(entry) => entry,
            None => {
                self.stack.push(Real::ZERO);
                Entry::default()
            }
        };
        edit(&mut entry);
        self.stack.set_x(entry.value());
        self.entry = Some(entry);
    }

    /// Computes `a op b`, setting flag 9 on overflow.
    fn arith(&mut self, op: ArithOp, a: Real, b: Real) -> Result<Real, Error> {
        Ok(self.checked(math::arith(op, a, b)?))
    }
}
