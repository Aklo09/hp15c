//! What a calculator shows and reports: the display, the formatted values and the
//! read-only getters.

use crate::display;
use crate::invariant::Invariant;
use crate::keyboard::{Cancel, Held, Overlay, Shown};
use crate::parser::Prefix;
use crate::program;
use crate::{
    AngleMode, Annunciators, Calculator, Digit, Error, ImaginaryStack, Lcd, Matrix, MatrixName,
    MemoryStatus, Notation, Op, Pending, RadixMark, RunState, StackRegister, StorageRegister,
    Value,
};

impl Calculator {
    /// Returns what the display shows now.
    ///
    /// This is X or the number being keyed in, or in program mode the current line. It
    /// can also be an error, a temporary display such as that of MEM, or `running` while
    /// a program runs.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Key};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press(Key::F);
    /// let display = calc.display();
    /// assert_eq!(display.text, "0.0000");
    /// assert!(display.annunciators.f);
    /// ```
    pub fn display(&self) -> Lcd {
        self.counting(|c| c.display_impl())
    }

    /// Formats a value as the display would show it in X.
    ///
    /// It uses the current display format (FIX, SCI or ENG and its digits) and radix
    /// mark. This is for front ends that show more than the real calculator: Y, Z, T,
    /// LASTx, a storage register or a matrix element.
    ///
    /// A number gets the display's rounding, the switch from FIX to scientific form when
    /// it does not fit, and the digit separators. A descriptor gets the matrix name, its
    /// dimensions and two dashes for an LU form (`A     2  3`, `C--   8  8`). The number
    /// being keyed in can look different; [`Calculator::display`] shows it as typed.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, MatrixName, StackRegister, Value};
    ///
    /// let mut calc = Calculator::new();
    /// // 1234.5678 ENTER 2 leaves 1234.5678 in Y.
    /// calc.press_keys("1 2 3 4 . 5 6 7 8 ENTER 2")?;
    /// let y = calc.stack(StackRegister::Y);
    /// assert_eq!(calc.format(y), "1,234.5678");
    ///
    /// // SCI 2 changes how the same value is shown.
    /// calc.press_keys("f 8 2")?;
    /// assert_eq!(calc.format(y), "1.23     03");
    ///
    /// // The descriptor of matrix B, which is 0 × 0.
    /// assert_eq!(calc.format(Value::Matrix(MatrixName::B)), "b     0  0");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn format(&self, value: Value) -> String {
        self.counting(|c| c.format_impl(value))
    }

    pub(crate) fn format_impl(&self, value: Value) -> String {
        match value {
            Value::Number(x) => self
                .radix_mark
                .apply(display::format_real(x, self.display_format.notation())),
            Value::Matrix(name) => {
                let m = self.matrices.get(name);
                display::descriptor_text(name, m.rows(), m.cols(), m.is_lu())
            }
        }
    }

    pub(crate) fn display_impl(&self) -> Lcd {
        let timed_out = matches!(
            self.held,
            Some(Held::Deferred {
                cancel: Cancel::Cancelled,
                ..
            })
        );
        Lcd {
            text: self.display_text(self.held),
            blinking: self.flags.overflow(),
            annunciators: self.annunciators(timed_out),
        }
    }

    /// Returns the text of a deferred operation's display, written with the radix mark
    /// of the calculator.
    ///
    /// A program line's keycodes and an element are made with `.` as the mark and `,` as
    /// the separator, and the mark swaps them if it is `,`. A matrix descriptor has no
    /// `.` or `,`.
    fn shown_text(&self, shows: Shown) -> String {
        let text = match shows {
            Shown::Line(line) => display::program_line_text(line, self.program.line(line)),
            Shown::Element {
                matrix,
                row,
                column,
            } => format!("{}{row:>3},{column}", matrix.display_letter()),
            Shown::Descriptor(name) => self.format_impl(Value::Matrix(name)),
        };
        self.radix_mark.apply(text)
    }

    /// Returns the text of the display. The first of these that applies decides it: an
    /// error, a running program, the operation of a held key (`Held::Deferred`), the
    /// current line while a key is held as `Held::ShowsLine`, the MEM, imaginary X and
    /// mantissa overlays, the current line in program mode, the number being keyed in,
    /// and X.
    fn display_text(&self, held: Option<Held>) -> String {
        let mark = self.radix_mark;
        let program_line = || {
            let line = self.program.current();
            mark.apply(display::program_line_text(line, self.program.current_op()))
        };
        if let Some(e) = self.error {
            format!(" Error {:>2}", e.number())
        } else if self.run_state() == RunState::Running {
            " running".to_string()
        } else if let Some(Held::Deferred { shows, cancel, .. }) = held {
            if cancel == Cancel::Cancelled {
                "null".to_string()
            } else {
                self.shown_text(shows)
            }
        } else if held == Some(Held::ShowsLine) {
            program_line()
        } else if self.overlay == Overlay::Memory {
            self.memory_status_impl().to_string()
        } else if let Some(i) = self
            .stack
            .imaginary()
            .filter(|_| self.overlay == Overlay::Imaginary)
        {
            self.format_impl(Value::Number(i.x()))
        } else if self.overlay == Overlay::Mantissa {
            self.mantissa_digits_impl()
        } else if self.program_mode {
            program_line()
        } else if let Some(entry) = &self.entry {
            mark.apply(entry.text())
        } else {
            self.format_impl(self.stack.x_value())
        }
    }

    /// Returns the annunciators. `timed_out` is whether `hold_timeout` cancelled the
    /// waiting operation of a held key.
    fn annunciators(&self, timed_out: bool) -> Annunciators {
        let prefix = self.parser.prefix();
        // The firmware lights no annunciator while it shows `null` (measured on the
        // HP-15C ROM in a simulator, with USER, RAD, GRAD and complex mode on).
        if self.error.is_none() && timed_out {
            Annunciators::default()
        } else {
            Annunciators {
                user: self.parser.user_mode(),
                f: prefix == Prefix::F || self.parser.awaiting_gold_argument(),
                g: prefix == Prefix::G || self.parser.awaiting_blue_argument(),
                rad: self.angle == AngleMode::Rad,
                grad: self.angle == AngleMode::Grad,
                complex: self.flags.complex(),
                prgm: self.program_mode,
                ..Annunciators::default()
            }
        }
    }

    /// Returns the instruction that waits for its argument, or `None` if none does.
    ///
    /// It includes the argument keys typed so far. The real calculator does not show
    /// this, so it is an extra for front ends. An `f` or `g` prefix alone is not an
    /// instruction and gives `None`; see [`Pending`] for what an `f` after an instruction
    /// does.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{ArithOp, Calculator, Pending};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("STO + .")?;
    /// assert_eq!(
    ///     calc.pending(),
    ///     Some(Pending::Sto { arith: Some(ArithOp::Add), dot: true })
    /// );
    /// // A register digit completes the instruction.
    /// calc.press_keys("3")?;
    /// assert_eq!(calc.pending(), None);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn pending(&self) -> Option<Pending> {
        self.parser.pending()
    }

    /// Returns all 10 digits of X, without sign, decimal point or exponent.
    ///
    /// The real calculator shows them while `f CLEAR PREFIX` is held. If X holds a matrix
    /// descriptor, the result is ten zeros.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("2 ENTER 3 /")?;
    /// assert_eq!(calc.display().text, "0.6667");
    /// assert_eq!(calc.mantissa_digits(), "6666666667");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn mantissa_digits(&self) -> String {
        self.counting(|c| c.mantissa_digits_impl())
    }

    fn mantissa_digits_impl(&self) -> String {
        self.stack.x().digits()
    }

    /// Returns the contents of a stack register, a number or a matrix descriptor.
    ///
    /// In complex mode this is the real part. [`Calculator::imaginary_stack`] has the
    /// imaginary parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, MatrixName, StackRegister, Value};
    ///
    /// let mut calc = Calculator::new();
    /// // 2 ENTER 3 f DIM A makes A a 2 × 3 matrix, and RCL MATRIX A puts its descriptor in X.
    /// calc.press_keys("2 ENTER 3 f SIN sqrt RCL CHS sqrt")?;
    /// assert_eq!(calc.stack(StackRegister::X), Value::Matrix(MatrixName::A));
    /// assert_eq!(calc.stack(StackRegister::Y), Value::Number(3_u8.into()));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn stack(&self, register: StackRegister) -> Value {
        self.stack.value(register)
    }

    /// Returns the matrix with the given name, which is 0 × 0 until it is dimensioned.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, MatrixName, Real};
    ///
    /// let mut calc = Calculator::new();
    /// // 2 ENTER 3 f DIM A, then 7 STO MATRIX A stores 7 in every element.
    /// calc.press_keys("2 ENTER 3 f SIN sqrt 7 STO CHS sqrt")?;
    /// let a = calc.matrix(MatrixName::A);
    /// assert_eq!((a.rows(), a.cols()), (2, 3));
    /// assert_eq!(a.get(2, 3), Some(Real::from(7_u8)));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn matrix(&self, name: MatrixName) -> &Matrix {
        self.matrices.get(name)
    }

    /// Returns the name of the result matrix, where matrix operations store their result.
    ///
    /// It is A until RESULT or STO RESULT designates another.
    pub fn result_matrix(&self) -> MatrixName {
        self.matrices.result()
    }

    /// Returns `true` if complex mode is on, which is the same as flag 8 being set.
    ///
    /// `SF 8`, `f I` and `Re⇄Im` turn it on and `CF 8` turns it off. Turning it on takes
    /// 5 registers from the pool shared with data registers, matrices and program memory,
    /// and is Error 10 if they are not free.
    pub fn is_complex_mode(&self) -> bool {
        self.flags.complex()
    }

    /// Returns `true` if flag `n` is set.
    ///
    /// Flags 0 to 7 are free for programs, which set them with `SF`, clear them with `CF`
    /// and test them with `F?`. Flag 8 is complex mode ([`Calculator::is_complex_mode`]).
    /// Flag 9 is set by an overflow and makes the display blink ([`Lcd::blinking`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Digit};
    ///
    /// let mut calc = Calculator::new();
    /// assert!(!calc.flag(Digit::D3));
    /// calc.press_keys("g 4 3")?; // SF 3
    /// assert!(calc.flag(Digit::D3));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn flag(&self, n: Digit) -> bool {
        self.counting(|c| c.flags.get(n))
    }

    /// Returns the imaginary parts of the stack and LASTx, or `None` outside complex
    /// mode.
    ///
    /// Turning complex mode off discards them.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, StackRegister, Value};
    ///
    /// let mut calc = Calculator::new();
    /// assert!(calc.imaginary_stack().is_none());
    ///
    /// // f I turns complex mode on and makes 2 + 3i from Y = 2 and X = 3.
    /// calc.press_keys("2 ENTER 3 f TAN")?;
    /// assert_eq!(calc.stack(StackRegister::X), Value::Number(2_u8.into()));
    /// assert_eq!(calc.imaginary_stack().map(|i| i.x()), Some(3_u8.into()));
    ///
    /// // 4 + 5i goes on top, and the first number moves up in both stacks.
    /// calc.press_keys("4 ENTER 5 f TAN")?;
    /// assert_eq!(calc.stack(StackRegister::Y), Value::Number(2_u8.into()));
    /// assert_eq!(calc.imaginary_stack().map(|i| i.y()), Some(3_u8.into()));
    ///
    /// // CF 8 leaves complex mode.
    /// calc.press_keys("g 5 8")?;
    /// assert!(calc.imaginary_stack().is_none());
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn imaginary_stack(&self) -> Option<&ImaginaryStack> {
        self.stack.imaginary()
    }

    /// Returns the contents of a storage register, a number or a matrix descriptor.
    ///
    /// `register` is a [`StorageRegister`], or a [`Reg`](crate::Reg), which converts to one.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest allocated
    /// one ([`Calculator::highest_register`]). I, R0 and R1 always exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Error, Reg, StorageRegister, Value};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("7 STO TAN")?; // STO I
    /// assert_eq!(calc.register(Reg::I), Ok(Value::Number(7_u8.into())));
    ///
    /// // R20 is not allocated yet.
    /// let r20 = StorageRegister::new(20).ok_or("no R20")?;
    /// assert_eq!(calc.register(r20), Err(Error::ImproperRegister));
    ///
    /// // 30 DIM (i) allocates R0 to R30. Then 20 STO I, 7 STO (i) stores 7 in R20.
    /// calc.press_keys("3 0 f SIN COS 2 0 STO TAN 7 STO COS")?;
    /// assert_eq!(calc.highest_register(), 30);
    /// assert_eq!(calc.register(r20), Ok(Value::Number(7_u8.into())));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn register(&self, register: impl Into<StorageRegister>) -> Result<Value, Error> {
        let register = register.into();
        self.counting(|c| c.register_impl(register))
    }

    fn register_impl(&self, register: StorageRegister) -> Result<Value, Error> {
        self.memory.read(register.into())
    }

    /// Returns the number of the highest allocated data register, from 1 to 65.
    ///
    /// It starts at 19, which is R.9, and `DIM (i)` changes it. It is an indirect number,
    /// as [`StorageRegister::number`] gives it.
    pub fn highest_register(&self) -> u8 {
        self.counting(|c| c.highest_register_impl())
    }

    fn highest_register_impl(&self) -> u8 {
        self.memory.highest()
    }

    /// Returns `true` if USER mode is on.
    ///
    /// It is on exactly when the USER annunciator is lit ([`Lcd::annunciators`]).
    /// `f USER` toggles it. While it is on, the unshifted A to E keys call the labels
    /// A to E and `f` gives their functions.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// assert!(!calc.is_user_mode());
    /// calc.press_keys("f RCL")?; // f USER
    /// assert!(calc.is_user_mode());
    /// assert!(calc.display().annunciators.user);
    /// calc.press_keys("f RCL")?;
    /// assert!(!calc.is_user_mode());
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn is_user_mode(&self) -> bool {
        self.parser.user_mode()
    }

    /// Returns `true` if the calculator is in program (P/R) mode, where keys record
    /// program lines.
    pub fn is_program_mode(&self) -> bool {
        self.program_mode
    }

    /// Returns the number of the current program line, where 0 is the top of program
    /// memory.
    ///
    /// In Run mode this is the line that runs next, and line 000 runs line 001. In
    /// program mode it is the line shown, and the next instruction is recorded after it.
    pub fn current_line(&self) -> usize {
        self.program.current()
    }

    /// Returns the program, starting with line 001.
    ///
    /// Line 000 holds no instruction and is not included, so line `n` is at index
    /// `n - 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Digit, Op};
    ///
    /// let mut calc = Calculator::new();
    /// // Record 2 and ENTER in program mode.
    /// calc.press_keys("g R/S 2 ENTER")?;
    /// assert_eq!(calc.program_lines(), [Op::Digit(Digit::D2), Op::Enter]);
    /// assert_eq!(calc.current_line(), 2);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn program_lines(&self) -> &[Op] {
        self.program.lines()
    }

    /// Returns how memory is divided between data registers, the program and free
    /// registers.
    ///
    /// This is what MEM (`g RCL`) shows. Data registers above R1, program lines and the
    /// following take registers from one shared pool: complex mode 5, each matrix element
    /// 1, a SOLVE in progress 5, and a ∫ in progress 23 (with or without a SOLVE).
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// // The highest data register is 19 (R.9), and 46 registers are free.
    /// assert_eq!(calc.memory_status().to_string(), "19 46  0-0");
    ///
    /// // A program of 4 bytes takes one register of 7 bytes, so 3 bytes of it are left.
    /// calc.press_keys("g R/S 2 ENTER 3 +")?;
    /// assert_eq!(calc.memory_status().to_string(), "19 45  1-3");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn memory_status(&self) -> MemoryStatus {
        self.counting(|c| c.memory_status_impl())
    }

    pub(crate) fn memory_status_impl(&self) -> MemoryStatus {
        let pool = self.pool();
        let pp = pool.program_registers;
        MemoryStatus {
            highest_data_register: pool.highest_data_register,
            uncommitted_registers: u8::try_from(pool.free().unwrap_or(0)).or_invariant(u8::MAX),
            program_registers: u8::try_from(pp).or_invariant(u8::MAX),
            spare_bytes: u8::try_from(pp * program::BYTES_PER_REGISTER - self.program.bytes())
                .or_invariant(0),
        }
    }

    /// Returns the angle mode: degrees, radians or grads.
    pub fn angle_mode(&self) -> AngleMode {
        self.angle
    }

    /// Returns the display format, which is FIX, SCI or ENG with its number of digits.
    pub fn notation(&self) -> Notation {
        self.display_format.notation()
    }

    /// Returns the character used as radix mark, a point or a comma.
    ///
    /// [`Calculator::swap_digit_separators`] changes it.
    pub fn radix_mark(&self) -> RadixMark {
        self.radix_mark
    }

    /// Swaps the radix mark and the digit separator, from `1,234.5` to `1.234,5` or back.
    ///
    /// On the real calculator, switching it on while `.` is held does this (Owner's
    /// Handbook p. 61). Switching off is not modeled, so no sequence of keys has this
    /// effect here.
    ///
    /// It ends the number being keyed in, as ENTER does, so a number that overflowed
    /// sets flag 9 and makes the display blink. Nothing else in the calculator changes.
    /// The new marks appear in every displayed number, in the keycodes of a displayed
    /// program line (`001-42.21.11` for `LBL A`) and in the matrix element shown while
    /// its key is held (`A  1.1`), also when the swap comes during the hold. The display
    /// of MEM, matrix descriptors, errors and the [program text](crate#program-text) stay
    /// the same.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RadixMark};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("1 2 3 4 5 . 6 7")?;
    /// assert_eq!(calc.display().text, "12,345.67");
    /// calc.swap_digit_separators();
    /// assert_eq!(calc.radix_mark(), RadixMark::Comma);
    /// // The number is no longer being keyed in, so it shows in FIX 4.
    /// assert_eq!(calc.display().text, "12.345,6700");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn swap_digit_separators(&mut self) {
        self.counting_mut(|c| c.swap_digit_separators_impl())
    }

    fn swap_digit_separators_impl(&mut self) {
        self.end_entry();
        self.radix_mark = self.radix_mark.swapped();
    }
}
