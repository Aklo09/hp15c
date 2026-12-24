//! Key presses, holds and releases: `Calculator::press` and its helpers.

use crate::exec::Run;
use crate::keys;
use crate::matrix::Value;
use crate::storage::Place;
use crate::{Calculator, Error, Key, MatrixFn, MatrixName, MonadicFn, Op, ParseKeyError};

/// What the display shows in place of its usual content until the next key press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) enum Overlay {
    /// The usual display.
    #[default]
    None,
    /// The memory allocation, after MEM.
    Memory,
    /// The imaginary part of X, after `f (i)`. Needs complex mode and Run mode.
    Imaginary,
    /// The mantissa digits of X, after `f CLEAR PREFIX`. Needs Run mode.
    Mantissa,
}

/// A key held down by [`Calculator::hold`] and not yet released.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Held {
    /// A key that defers nothing and shows the usual display.
    Plain,
    /// A BST held in Run mode: the display shows the current program line until the
    /// release.
    ShowsLine,
    /// An operation that happens when its key comes up instead of when it goes down.
    Deferred {
        /// The operation that runs on the release, unless `cancel` is [`Cancel::Cancelled`].
        op: Op,
        /// What the display shows until the release.
        shows: Shown,
        /// How [`Calculator::hold_timeout`] treats the operation, and whether it has
        /// already cancelled it.
        cancel: Cancel,
    },
}

/// What the display shows while a deferred operation waits for the release.
///
/// The text is made when the display is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// SST: the program line it holds, with its instruction.
    Line(usize),
    /// A matrix element, shown as `A  1,1`.
    Element {
        matrix: MatrixName,
        row: usize,
        column: usize,
    },
    /// The descriptor of a matrix, the result matrix of the operation.
    Descriptor(MatrixName),
}

/// How [`Calculator::hold_timeout`] treats a deferred operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cancel {
    /// The timeout does not cancel the operation.
    Never,
    /// The timeout cancels the operation, and has not come yet.
    Armed,
    /// The hold timed out: the display shows `null` and the release does nothing.
    Cancelled,
}

impl Calculator {
    /// Presses a key and releases it at once.
    ///
    /// A prefix such as `f`, or an instruction that needs an argument such as `STO`,
    /// waits for the keys that complete it. The instruction then runs, and
    /// [`Calculator::display`] shows the result. For a key that goes down and comes up at
    /// different times, use [`Calculator::hold`] and [`Calculator::release`]. A key that
    /// is already held down is released first.
    ///
    /// # Errors on the display
    ///
    /// An instruction that fails shows `Error` and a number, and leaves the stack and
    /// registers unchanged. The next key only clears the error.
    ///
    /// A SOLVE that finds no root is different: it shows Error 8 and leaves its last
    /// estimates on the stack (see [`Op::Solve`]).
    ///
    /// An overflow is not an error. It sets flag 9 and makes the display blink until `←`
    /// or ON is pressed. `←` then does nothing else, unless a prefix or an argument is
    /// pending. Other keys work normally.
    ///
    /// # Modes
    ///
    /// - In program mode ([`Calculator::is_program_mode`]), a programmable instruction is
    ///   recorded as a program line instead of run, and `←` deletes the current line.
    /// - While a program is running or paused ([`Calculator::run_state`]), any key stops
    ///   it and does nothing else.
    ///
    /// # Temporary displays
    ///
    /// These show something until the next key, which then works normally:
    ///
    /// - MEM shows the memory status.
    /// - `f (i)` shows the imaginary part of X. It is Error 3 outside complex mode, and
    ///   does nothing in program mode.
    /// - `f CLEAR PREFIX` shows the 10 digits of X ([`Calculator::mantissa_digits`]) in
    ///   Run mode.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Key};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press(Key::D9);
    /// calc.press(Key::Sqrt);
    /// assert_eq!(calc.display().text, "3.0000");
    ///
    /// // 3 ÷ 0 is an error, and the 5 only clears it.
    /// calc.press(Key::D0);
    /// calc.press(Key::Divide);
    /// assert_eq!(calc.display().text, " Error  0");
    /// calc.press(Key::D5);
    /// assert_eq!(calc.display().text, "0.0000");
    /// ```
    pub fn press(&mut self, key: Key) {
        self.counting_mut(|c| {
            c.release_impl();
            c.key_down(key, false);
        })
    }

    /// Puts a key down and leaves it down until [`Calculator::release`].
    ///
    /// Most keys act at once, exactly as with [`Calculator::press`]. In Run mode with no
    /// program running, three kinds only change the display, and act at the release:
    ///
    /// - `SST` shows the program line it will run, such as `001-42,21,11` (Owner's
    ///   Handbook p. 83).
    /// - The last key of an instruction on a matrix element shows the matrix name and the
    ///   element's row and column, such as `A  1,1`. The instructions are `STO` and `RCL`
    ///   in all their forms, `x⇄`, `DSE` and `ISG`, with a matrix letter or with `(i)`
    ///   when I holds a descriptor. The advance of R0 and R1 in USER mode also waits for
    ///   the release. If the element does not exist, or its row or column is a
    ///   descriptor, the key acts at once and the error shows.
    /// - A matrix operation that stores into the result matrix (`+ − × ÷` and `1/x` with
    ///   a descriptor, MATRIX 5, 6 and 9) shows the descriptor of the result matrix. If it
    ///   fails, the key acts at once and the error shows, except that Error 10, and
    ///   Error 0 for a matrix that cannot be inverted, wait for the release.
    ///
    /// The displays of MEM, `f (i)` and `f CLEAR PREFIX` end at the release. `BST` in Run
    /// mode moves back one line at once and shows that line until the release; with
    /// [`Calculator::press`] it shows X.
    ///
    /// Another key that is still held is released first. When the key stops a running
    /// program, this does the same as [`Calculator::press`]. In program mode none of the
    /// keys above waits either, and the one difference is MEM: a held one shows the memory
    /// status only until the release, while a pressed one shows it until the next key.
    ///
    /// The calculator has no clock. A front end that sees a key held for about 3 seconds
    /// calls [`Calculator::hold_timeout`], or leaves that to [`Driver`](crate::Driver).
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Key};
    ///
    /// let mut calc = Calculator::new();
    /// // Most keys act before they come up.
    /// calc.press_keys("5 ENTER 4")?;
    /// calc.hold(Key::Add);
    /// assert_eq!(calc.display().text, "9.0000");
    /// calc.release();
    ///
    /// // f CLEAR PREFIX shows the 10 digits of X while it is held.
    /// calc.press_keys("f")?;
    /// calc.hold(Key::Backspace);
    /// assert_eq!(calc.display().text, "9000000000");
    /// calc.release();
    /// assert_eq!(calc.display().text, "9.0000");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn hold(&mut self, key: Key) {
        // A held `BST` was measured: hardware check 87.
        self.counting_mut(|c| {
            c.release_impl();
            c.key_down(key, true);
        })
    }

    /// Releases the key put down by [`Calculator::hold`].
    ///
    /// An instruction that was waiting for the release runs now, unless
    /// [`Calculator::hold_timeout`] cancelled it. A display that lasts only while the key
    /// is held ends. Does nothing if no key is held.
    pub fn release(&mut self) {
        self.counting_mut(|c| c.release_impl())
    }

    /// Tells the calculator that the held key has been down for about 3 seconds.
    ///
    /// This cancels an instruction on a matrix element, or a matrix operation, that waits for
    /// the release (see [`Calculator::hold`]). The display shows `null` without
    /// annunciators until the release, which then does nothing. A number that was being
    /// keyed in is complete: the next digit starts a new one. Any other held key is
    /// unaffected: `SST` still runs its line at the release. Does nothing if no key is
    /// held.
    ///
    /// The calculator has no clock, so the caller measures the time.
    /// [`Driver`](crate::Driver) does it for a front end.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Key, MatrixName, Real};
    ///
    /// let mut calc = Calculator::new();
    /// // Make A a 1 × 1 matrix and set R0 and R1 to 1, then start 5 STO A.
    /// calc.press_keys("1 ENTER f SIN sqrt f CHS 1 5 STO")?;
    /// calc.hold(Key::Sqrt);
    /// assert_eq!(calc.display().text, "A  1,1");
    ///
    /// calc.hold_timeout();
    /// assert_eq!(calc.display().text, "null");
    /// calc.release();
    /// // Nothing was stored.
    /// assert_eq!(calc.matrix(MatrixName::A).get(1, 1), Some(Real::ZERO));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn hold_timeout(&mut self) {
        // Measured for the element of a USER-mode STO (hardware check 86), and for the
        // other cases and the end of the number on the original firmware.
        if let Some(Held::Deferred { cancel, .. }) = &mut self.held
            && *cancel == Cancel::Armed
        {
            *cancel = Cancel::Cancelled;
            self.end_entry();
        }
    }

    /// Returns `true` if a key put down by [`Calculator::hold`] is not released yet.
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    fn release_impl(&mut self) {
        let Some(held) = self.held.take() else {
            return;
        };
        self.overlay = Overlay::None;
        if let Held::Deferred { op, cancel, .. } = held
            && cancel != Cancel::Cancelled
            && let Err(e) = self.press_op(op)
        {
            self.error = Some(e);
        }
    }

    /// Handles a key going down. `hold` says whether it stays down, which defers an
    /// operation that acts on release.
    pub(crate) fn key_down(&mut self, key: Key, hold: bool) {
        if self.execution.run != Run::Stopped {
            // A key halts a running or paused program and is otherwise ignored.
            self.stop();
            self.parser.reset();
            return;
        }
        if hold {
            self.held = Some(Held::Plain);
        }
        self.overlay = Overlay::None;
        if key == Key::On {
            self.flags.set_overflow(false);
        }
        if self.error.take().is_some() {
            self.parser.reset();
            return;
        }
        if key == Key::Backspace
            && !self.program_mode
            && self.flags.overflow()
            && self.parser.is_idle()
        {
            self.flags.set_overflow(false);
            return;
        }
        let (op, cancelled) = self.parser.feed_checked(key);
        let op = match op {
            // A ← that cancels an instruction clears X, even with a number being keyed in
            // or flag 9 set. The original firmware does this.
            Some(Op::Backspace) if cancelled && !self.program_mode => Op::ClearX,
            Some(op) => op,
            None => return,
        };
        if hold && let Some((shows, cancel)) = self.defer(op) {
            self.held = Some(Held::Deferred { op, shows, cancel });
            return;
        }
        if let Err(e) = self.press_op(op) {
            self.error = Some(e);
        } else if op == Op::BackStep
            && !self.program_mode
            && let Some(held) = &mut self.held
        {
            *held = Held::ShowsLine;
        }
    }

    /// Returns what a held key shows and whether a timeout cancels it, or `None` if `op`
    /// acts at once.
    ///
    /// The operations that act on release are `SST`, one that reads or writes a matrix
    /// element, and a matrix operation that stores into the result matrix.
    fn defer(&self, op: Op) -> Option<(Shown, Cancel)> {
        if self.program_mode {
            return None;
        }
        match op {
            Op::SingleStep => {
                let Some(line) = self.next_line() else {
                    return Some((Shown::Line(0), Cancel::Never));
                };
                // SST defers nothing on a line that does not exist.
                self.program
                    .line(line)
                    .is_some()
                    .then_some((Shown::Line(line), Cancel::Never))
            }
            Op::Sto(reg)
            | Op::Rcl(reg)
            | Op::StoArith(_, reg)
            | Op::RclArith(_, reg)
            | Op::Exchange(reg)
            | Op::Isg(reg)
            | Op::Dse(reg) => Self::shown_element(self.resolve(reg)),
            Op::StoUser(arg) | Op::RclUser(arg) => Self::shown_element(self.resolve(arg.into())),
            Op::StoRowCol(arg) | Op::RclRowCol(arg) => {
                Self::shown_element(self.element_by_stack(arg))
            }
            op if self.writes_result_matrix(op) && !self.fails_at_once(op) => {
                Some((Shown::Descriptor(self.matrices.result()), Cancel::Armed))
            }
            _ => None,
        }
    }

    /// Returns `true` if the matrix operation `op` shows an error as soon as its key goes
    /// down. Two errors wait for the release: Error 10, for a result matrix that does not
    /// fit in memory, and Error 0 for a zero on the diagonal of an LU form. A division by
    /// the number 0 does not wait.
    fn fails_at_once(&self, op: Op) -> bool {
        match self.clone().press_op(op) {
            Ok(()) | Err(Error::InsufficientMemory) => false,
            Err(Error::ImproperMath) => matches!(self.stack.x_value(), Value::Number(_)),
            Err(_) => true,
        }
    }

    /// Returns the display of the matrix element at `place`, which a timeout cancels, or
    /// `None` if `place` is a register or an error.
    fn shown_element(place: Result<Place, Error>) -> Option<(Shown, Cancel)> {
        let Ok(Place::Element {
            matrix,
            row,
            column,
        }) = place
        else {
            return None;
        };
        Some((
            Shown::Element {
                matrix,
                row,
                column,
            },
            Cancel::Armed,
        ))
    }

    /// Returns `true` if `op`, with the stack as it is, stores into the result matrix.
    fn writes_result_matrix(&self, op: Op) -> bool {
        let (x, y) = (self.stack.x_value(), self.stack.y_value());
        let (x_matrix, y_matrix) = (x.as_matrix().is_some(), y.as_matrix().is_some());
        match op {
            Op::Arith(_) => x_matrix || y_matrix,
            Op::Monadic(MonadicFn::Reciprocal) | Op::Matrix(MatrixFn::Determinant) => x_matrix,
            Op::Matrix(MatrixFn::TransposeMultiply | MatrixFn::Residual) => x_matrix && y_matrix,
            _ => false,
        }
    }

    /// Presses a sequence of keys, given by name and separated by whitespace.
    ///
    /// A name is the [`Key::mnemonic`] of a key, which is close to its main label:
    /// `ENTER`, `STO`, `sqrt` for `√x`. Names are case-sensitive. Each digit is a key of
    /// its own, so 10 is `1 0`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseKeyError`] with the first word that is not the name of a key. No
    /// key is pressed in that case. Errors of the calculator are not returned; they show
    /// on the display.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, ParseKeyError};
    ///
    /// let mut calc = Calculator::new();
    /// // FIX 2 is the gold function of the 7 key, followed by a digit.
    /// calc.press_keys("f 7 2 1 0 ENTER 4 /")?;
    /// assert_eq!(calc.display().text, "2.50");
    ///
    /// // `10` is not a key, so the 5 is not pressed either.
    /// assert_eq!(calc.press_keys("5 10"), Err(ParseKeyError("10".to_owned())));
    /// assert_eq!(calc.display().text, "2.50");
    /// # Ok::<(), ParseKeyError>(())
    /// ```
    pub fn press_keys(&mut self, keys: &str) -> Result<(), ParseKeyError> {
        let sequence = keys::parse_sequence(keys)?;
        for key in sequence {
            self.press(key);
        }
        Ok(())
    }
}
