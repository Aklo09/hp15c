//! Key presses, holds and releases: `Calculator::press` and its helpers.

use crate::display;
use crate::exec::Run;
use crate::keys;
use crate::storage::Place;
use crate::{Calculator, ElementArg, Key, MatrixFn, MonadicFn, Op, ParseKeyError, RegArg, Value};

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
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Held {
    /// The operation that waits for the release, with what the display shows meanwhile.
    pub(crate) deferred: Option<Deferred>,
    /// Whether the display shows the current program line until the release, as for a
    /// BST held in Run mode.
    pub(crate) shows_line: bool,
}

/// An operation that happens when its key comes up instead of when it goes down.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Deferred {
    op: Op,
    /// What the display shows while the key is held, written with `.` as the radix mark
    /// and `,` as the separator. The display swaps them if the current radix mark is `,`.
    pub(crate) text: String,
    /// Whether [`Calculator::hold_timeout`] cancels the operation.
    cancellable: bool,
    /// Whether the hold timed out: the display shows `null` and the release does nothing.
    pub(crate) cancelled: bool,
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
    /// - The matrix letter A to E that completes a `STO` or `RCL` of an element (with or
    ///   without `+ − × ÷`, and in USER mode) shows the matrix name and the element's row
    ///   and column, such as `A  1,1`. The advance of R0 and R1 in USER mode also waits
    ///   for the release. If the element does not exist, or R0 or R1 holds a descriptor,
    ///   the key acts at once and the error shows.
    /// - A matrix operation that stores into the result matrix (`+ − × ÷` and `1/x` with
    ///   a descriptor, MATRIX 5, 6 and 9) shows the descriptor of the result matrix.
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
        // A held `BST` was measured: check 87 in `docs/checks-round4.md`.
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
    /// This cancels a matrix element STO or RCL, or a matrix operation, that waits for
    /// the release (see [`Calculator::hold`]). The display shows `null` without
    /// annunciators until the release, which then does nothing. Any other held key is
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
        // Measured for the element of a USER-mode STO (check 86 in
        // `docs/checks-round4.md`); the other cases are inferred.
        if let Some(Held {
            deferred: Some(d), ..
        }) = &mut self.held
            && d.cancellable
        {
            d.cancelled = true;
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
        if let Some(d) = held.deferred
            && !d.cancelled
            && let Err(e) = self.press_op(d.op)
        {
            self.error = Some(e);
        }
    }

    /// Handles a key going down. `hold` says whether it stays down, which defers an
    /// operation that acts on release.
    pub(crate) fn key_down(&mut self, key: Key, hold: bool) {
        if self.run != Run::Stopped {
            // A key halts a running or paused program and is otherwise ignored.
            self.stop();
            self.parser.reset();
            return;
        }
        if hold {
            self.held = Some(Held {
                deferred: None,
                shows_line: false,
            });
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
        let Some(op) = self.parser.feed(key) else {
            return;
        };
        if hold && let Some(deferred) = self.defer(op) {
            self.held = Some(Held {
                deferred: Some(deferred),
                shows_line: false,
            });
            return;
        }
        if let Err(e) = self.press_op(op) {
            self.error = Some(e);
        } else if op == Op::BackStep
            && !self.program_mode
            && let Some(held) = &mut self.held
        {
            held.shows_line = true;
        }
    }

    /// Returns what a held key shows and does on release, or `None` if `op` acts at once.
    ///
    /// The operations that act on release are `SST`, the element of a matrix STO or RCL,
    /// and a matrix operation that stores into the result matrix.
    fn defer(&self, op: Op) -> Option<Deferred> {
        if self.program_mode {
            return None;
        }
        let (text, cancellable) = match op {
            Op::SingleStep => {
                let line = self.program.current().max(1);
                let shown = self.program.line(line)?;
                let text = display::program_line_text(line, Some(shown));
                (text, false)
            }
            Op::Sto(reg @ RegArg::Matrix(_))
            | Op::Rcl(reg @ RegArg::Matrix(_))
            | Op::StoArith(_, reg @ RegArg::Matrix(_))
            | Op::RclArith(_, reg @ RegArg::Matrix(_)) => (self.element_text(reg)?, true),
            Op::StoUser(arg) | Op::RclUser(arg) if matches!(arg, ElementArg::Matrix(_)) => {
                (self.element_text(arg.into())?, true)
            }
            op if self.writes_result_matrix(op) => (
                self.format_impl(Value::Matrix(self.matrices.result())),
                true,
            ),
            _ => return None,
        };
        Some(Deferred {
            op,
            text,
            cancellable,
            cancelled: false,
        })
    }

    /// Returns the display text of the element `reg` names at R0 and R1, such as
    /// `A  1,1`.
    ///
    /// It is the matrix name, the row right-aligned in 3 cells, a comma and the column.
    /// `None` if the element cannot be resolved.
    fn element_text(&self, reg: RegArg) -> Option<String> {
        let Ok(Place::Element {
            matrix,
            row,
            column,
        }) = self.resolve(reg)
        else {
            return None;
        };
        Some(format!("{}{row:>3},{column}", matrix.display_letter()))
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
