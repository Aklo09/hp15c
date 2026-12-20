//! An emulator of the HP-15C scientific calculator, as a library without a user
//! interface.
//!
//! [`Calculator`] takes key presses and gives back the display and the rest of the
//! calculator's state. It reimplements the behavior described in the *HP-15C Owner's
//! Handbook* and contains no HP code (ROM).
//!
//! ```
//! use hp15c_core::Calculator;
//!
//! let mut calc = Calculator::new();
//! // (9 − 4) × 6. Each word is one key.
//! calc.press_keys("9 ENTER 4 - 6 *")?;
//! assert_eq!(calc.display().text, "30.0000");
//! # Ok::<(), hp15c_core::ParseKeyError>(())
//! ```
//!
//! # Overview
//!
//! - [`Calculator`] is the whole machine. Besides the display, it gives access to what
//!   the real calculator hides, such as the whole stack, the registers and the program.
//! - [`Key`] is a key of the keyboard, with the labels and the position needed to draw
//!   it.
//! - [`Display`] is what the display shows: the digits and the annunciators.
//! - [`Driver`] does the timing for a front end: it runs programs a frame at a time and
//!   notices when a key is held.
//! - [`Op`] is one complete instruction, such as `STO 3`, which can take several keys. A
//!   program is a list of them.
//! - [`Value`] is what a register holds: a [`Real`], the calculator's 10-digit decimal
//!   number, or a descriptor, which names a [`Matrix`].
//! - [`math`] holds the calculator's functions on their own, for code that wants the
//!   calculator's arithmetic without a calculator.
//!
//! A mistake in a calculation, such as a division by zero, is not a Rust error. The
//! display shows ` Error  0`, as on the real calculator, and the next key clears it.
//! [`Error`] lists these conditions.
//!
//! # Running programs
//!
//! A program runs only while the caller calls [`Calculator::step`], so an endless loop in
//! it cannot hang the caller. [`Driver`] calls it once per frame and also times the `PSE`
//! pause.
//!
//! ```
//! use hp15c_core::{Calculator, RunState};
//!
//! let mut calc = Calculator::new();
//! // Key in LBL A, x², RTN in program mode.
//! calc.press_keys("g R/S f SST sqrt g sqrt g GSB g R/S")?;
//! // 7 f A starts the program with 7 in X.
//! calc.press_keys("7 f sqrt")?;
//! while calc.step(1000) != RunState::Stopped {}
//! assert_eq!(calc.display().text, "49.0000");
//! # Ok::<(), hp15c_core::ParseKeyError>(())
//! ```
//!
//! # What is emulated
//!
//! - **Numbers and functions:** number entry, the stack and LASTx, arithmetic, the
//!   scientific, conversion, probability and statistics functions, FIX, SCI and ENG
//!   display, and DEG, RAD and GRAD.
//! - **Registers and flags:** R0 to R65 with `DIM (i)`, the index register I and `(i)`,
//!   flags 0 to 9, ISG and DSE.
//! - **Programs:** line editing, labels, GTO, GSB and RTN with 7 return levels, the
//!   conditional tests, R/S, PSE, SST, BST and USER mode. SOLVE ([`Op::Solve`]) and ∫
//!   ([`Op::Integrate`]) work on a function written as a program, and each can run inside
//!   the other.
//! - **Complex numbers:** complex mode (flag 8) adds the imaginary stack. Arithmetic,
//!   powers, logarithms, trigonometric and hyperbolic functions, →P and →R then work on
//!   complex numbers, as [`math::complex`] describes.
//! - **Matrices:** matrices A to E, up to 64 elements in all, with arithmetic, the
//!   inverse, the functions MATRIX 0 to 9 ([`MatrixFn`]), and Py,x and Cy,x to convert
//!   complex matrices. Single elements work as registers ([`RegArg::Matrix`]). With a
//!   descriptor in I, `(i)` is an element of that matrix, and GTO I and GSB I go to the
//!   label with its letter. Operations that need a number give Error 1 when they meet a
//!   descriptor.
//!
//! Data registers, program lines, matrix elements and the imaginary stack share one pool
//! of registers, as on the real calculator. [`Calculator::memory_status`] tells how much
//! of it is free.
//!
//! # Differences from the real calculator
//!
//! - Switching the calculator off is not modeled. ON clears an error or the overflow
//!   blinking. Holding ON and `.` to swap the digit separators is a method instead,
//!   [`Calculator::swap_digit_separators`].
//! - The last digits of a few results differ, for example the sine of an angle of 10⁸
//!   radians or more.
//! - Some methods do what the real calculator cannot: [`Calculator::save_program`] and
//!   [`Calculator::load_program`] exchange programs as text, and [`Calculator::pending`]
//!   tells which instruction waits for its argument.
//!
//! # Program text
//!
//! [`Calculator::save_program`] writes a program as text and [`Calculator::load_program`]
//! reads it. Neither reads or writes files; that is left to the caller.
//!
//! The text has one program line per text line, written the way the Owner's Handbook
//! lists programs, followed by a comment with a readable name of the instruction:
//!
//! ```text
//! # HP-15C program: 3 lines, 3 bytes
//! 001-42,21,11  # LBL A
//! 002-   43 11  # x²
//! 003-   43 32  # RTN
//! ```
//!
//! A line that holds the "User" form of STO or RCL of a matrix element (keyed in while
//! USER mode was on, see [`Op::StoUser`]) has `u` in place of the dash, as the calculator
//! displays it:
//!
//! ```text
//! 004u   44 11  # USER STO A
//! ```
//!
//! ## Reading
//!
//! `#` starts a comment anywhere on a line, and blank lines are ignored. Each remaining
//! line holds an optional line number and the keycodes of one instruction:
//!
//! - The line number is digits followed by `-` or `u`, or three or more digits followed
//!   by whitespace or the end of the line. If it is present it must be the number of the
//!   next line, so a missing or repeated line is caught. A `000-` line without keycodes,
//!   before the first instruction, is skipped.
//! - A `u` before the keycodes, with or without a line number (`004u 44 11`, `u 44 11`),
//!   marks the "User" form. It is allowed only on STO and RCL of a letter A to E or
//!   `(i)`, and without it such a line is the plain form.
//! - Keycodes are separated by commas or whitespace. Each is one or two digits, or `.n`
//!   for the `.` key followed by the digit `n`.
//!
//! The keycodes mean what the same keys mean when pressed, so an abbreviated sequence
//! such as `44 25` (`STO f TAN`, which is `STO I`) is accepted. They must form exactly
//! one programmable instruction, and be the keycodes that the calculator lists for it.
//! That rejects a line such as `42 11`, which would otherwise read as a different
//! instruction.
//!
//! # Crate features
//!
//! - `serde`: implements `Serialize` and `Deserialize` for [`Calculator`], so that a
//!   front end can keep its state, and for the values and instructions it holds. Another
//!   version of this crate may not be able to read the saved state. Off by default.

// How a key press flows: `parser` tracks the `f` and `g` prefixes and pending arguments
// and turns `Key`s into a complete `Op`. `Calculator` runs the `Op`, or records it as a
// program line in program mode. `program_text` feeds keycodes to the same parser, which is
// therefore the only decoder.
//
// The public API is what is re-exported below, and `math`. Every other module is private.

mod digit;
mod display;
mod driver;
mod entry;
mod error;
mod exec;
mod flags;
mod invariant;
mod keys;
mod listing;
pub mod math;
mod matrix;
mod matrix_ops;
mod memory;
mod number;
mod op;
mod op_text;
mod parser;
mod pending;
mod program;
mod program_text;
mod stack;

pub use digit::Digit;
pub use display::{Annunciators, Display, DisplayCell, Notation, RadixMark};
pub use driver::{Driver, Wake};
pub use error::{Error, OutOfRange};
pub use exec::RunState;
pub use keys::{Key, KeyLabels, KeyPosition, ParseKeyError};
pub use listing::Listing;
pub use matrix::{Matrix, MatrixName, Value};
pub use memory::{MemoryStatus, Reg};
pub use number::{Arith, ParseRealError, Real};
pub use op::{
    AngleMode, ArithOp, DimArg, DyadicFn, ElementArg, FlagArg, FormatArg, FormatKind, Label,
    LiftEffect, MatrixFn, MonadicFn, Op, RegArg, StatFn, Target, Test,
};
pub use pending::Pending;
pub use program_text::{ProgramTextError, ProgramTextErrorKind};
pub use stack::{ImaginaryStack, StackRegister};

use std::sync::atomic::{AtomicU32, Ordering};

use display::DigitCount;
use entry::Entry;
#[cfg(feature = "serde")]
use exec::Return;
use exec::{IntegratorRun, ReturnStack, Run, SolverRun};
use flags::Flags;
use invariant::Invariant;
use math::integrate::{MAX_DIGITS, MIN_DIGITS};
use math::prob::Rng;
use math::stats::Sums;
use matrix::Matrices;
use matrix_ops::ComplexTransform;
use memory::{Memory, PoolUsage, Slot};
use parser::{Parser, Prefix};
use program::Program;
use stack::Stack;

/// An HP-15C calculator, with its keyboard, display, memory and settings.
///
/// Press keys with [`Calculator::press`] or [`Calculator::press_keys`] and read the
/// result from [`Calculator::display`]. The other methods read the state behind the
/// display, such as [`Calculator::stack`] and [`Calculator::register`].
///
/// A key that starts a program returns at once. The program runs while
/// [`Calculator::step`] is called.
///
/// With the `serde` feature, `Calculator` implements `Serialize` and `Deserialize`.
/// Deserializing fails if the saved parts contradict each other, for example if the
/// program does not fit in memory next to the registers. A held key and the count of
/// [`Calculator::internal_errors`] are not saved.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// // (9 − 4) × 6
/// calc.press_keys("9 ENTER 4 - 6 *")?;
/// assert_eq!(calc.display().text, "30.0000");
///
/// // FIX 2, then 1 ÷ 3.
/// calc.press_keys("f 7 2 1 ENTER 3 /")?;
/// assert_eq!(calc.display().text, "0.33");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
///
/// A calculator error shows on the display, and the next key only clears it:
///
/// ```
/// # use hp15c_core::Calculator;
/// # let mut calc = Calculator::new();
/// calc.press_keys("5 ENTER 0 /")?;
/// assert_eq!(calc.display().text, " Error  0");
/// calc.press_keys("ENTER")?;
/// assert_eq!(calc.display().text, "0.0000");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "CalculatorRepr"))]
pub struct Calculator {
    stack: Stack,
    memory: Memory,
    matrices: Matrices,
    flags: Flags,
    parser: Parser,
    entry: Option<Entry>,
    notation: Notation,
    radix_mark: RadixMark,
    angle: AngleMode,
    error: Option<Error>,
    rng: Rng,
    program: Program,
    program_mode: bool,
    overlay: Overlay,
    run: Run,
    returns: ReturnStack,
    solver: Option<SolverRun>,
    integrator: Option<IntegratorRun>,
    digits: DigitCount,
    /// The key held down by [`Calculator::hold`]. It is transient and not saved.
    #[cfg_attr(feature = "serde", serde(skip))]
    held: Option<Held>,
    #[cfg_attr(feature = "serde", serde(skip))]
    internal_errors: InternalErrors,
}

/// What the display shows in place of its usual content until the next key press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Overlay {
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
struct Held {
    /// The operation that waits for the release, with what the display shows meanwhile.
    deferred: Option<Deferred>,
    /// Whether the display shows the current program line until the release, as for a
    /// BST held in Run mode.
    shows_line: bool,
}

/// An operation that happens when its key comes up instead of when it goes down.
#[derive(Clone, Debug, PartialEq)]
struct Deferred {
    op: Op,
    /// What the display shows while the key is held, written with `.` as the radix mark
    /// and `,` as the separator. The display swaps them if the current radix mark is `,`.
    text: String,
    /// Whether [`Calculator::hold_timeout`] cancels the operation.
    cancellable: bool,
    /// Whether the hold timed out: the display shows `null` and the release does nothing.
    cancelled: bool,
}

/// The number of invariant fallbacks a [`Calculator`] has hit.
///
/// It is a diagnostic, not calculator state, so every two values compare equal: two
/// calculators in the same state are equal whatever their counts. The count is atomic so
/// that `&self` methods such as [`Calculator::display`] can record too.
#[derive(Debug, Default)]
struct InternalErrors(AtomicU32);

impl InternalErrors {
    fn get(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }

    /// Adds `n`, stopping at `u32::MAX`.
    fn add(&self, n: u32) {
        if n == 0 {
            return;
        }
        // Several threads can run `&self` methods of one calculator at once, so this
        // must be an atomic read-modify-write.
        let mut current = self.0.load(Ordering::Relaxed);
        while let Err(seen) = self.0.compare_exchange_weak(
            current,
            current.saturating_add(n),
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            current = seen;
        }
    }

    fn clear(&mut self) {
        *self.0.get_mut() = 0;
    }
}

impl Clone for InternalErrors {
    fn clone(&self) -> Self {
        InternalErrors(AtomicU32::new(self.get()))
    }
}

impl PartialEq for InternalErrors {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

const _: fn() = || {
    fn check<T: Send + Sync>() {}
    check::<Calculator>();
};

/// The shape of [`Calculator`] before the shared register pool is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct CalculatorRepr {
    stack: Stack,
    memory: Memory,
    matrices: Matrices,
    flags: Flags,
    parser: Parser,
    entry: Option<Entry>,
    notation: Notation,
    radix_mark: RadixMark,
    angle: AngleMode,
    error: Option<Error>,
    rng: Rng,
    program: Program,
    program_mode: bool,
    overlay: Overlay,
    run: Run,
    returns: ReturnStack,
    solver: Option<SolverRun>,
    integrator: Option<IntegratorRun>,
    digits: DigitCount,
}

#[cfg(feature = "serde")]
impl TryFrom<CalculatorRepr> for Calculator {
    type Error = String;

    fn try_from(v: CalculatorRepr) -> Result<Self, String> {
        let complex = v.flags.complex();
        if complex != v.stack.imaginary().is_some() {
            return Err(format!(
                "flag 8 is {} but the imaginary stack is {}",
                if complex { "set" } else { "clear" },
                if complex { "missing" } else { "present" }
            ));
        }
        if v.overlay == Overlay::Imaginary && (!complex || v.program_mode) {
            return Err("the imaginary X display needs complex mode and Run mode".to_string());
        }
        if v.overlay == Overlay::Mantissa && v.program_mode {
            return Err("the mantissa display needs Run mode".to_string());
        }
        let (dd, pp) = (v.memory.highest(), v.program.registers());
        let elements = v.matrices.count();
        let pool = PoolUsage {
            highest_data_register: dd,
            program_registers: pp,
            complex,
            matrix_elements: elements,
            iteration_registers: memory::iteration_registers(
                v.solver.is_some(),
                v.integrator.is_some(),
            ),
        };
        if pool.free().is_none() {
            return Err(format!(
                "data registers up to R{dd}, {pp} program registers, {elements} matrix \
                 elements, the complex stack (when on) and the SOLVE or integration in \
                 progress (when there is one) do not fit in the pool"
            ));
        }
        let entries = v.returns.entries();
        check_iteration(
            entries,
            &v.program,
            "SOLVE",
            Return::Solver,
            v.solver.as_ref().map(|run| (run.in_program, run.entry)),
        )?;
        check_iteration(
            entries,
            &v.program,
            "integration",
            Return::Integrator,
            v.integrator.as_ref().map(|run| (run.in_program, run.entry)),
        )?;
        if !v.digits.matches(v.notation) {
            return Err(format!(
                "the integration digit count {} does not match the display format {} {}",
                v.digits.get(),
                v.notation.kind,
                v.notation.digits
            ));
        }
        let last_return = v.program.len() + 1;
        if let Some(line) = entries.iter().find_map(|r| match r {
            Return::Line(l) if *l == 0 || *l > last_return => Some(l),
            _ => None,
        }) {
            return Err(format!(
                "return line {line} is outside the program of {} lines",
                v.program.len()
            ));
        }
        if v.run != Run::Stopped && (v.program_mode || v.error.is_some()) {
            return Err(format!(
                "a program cannot be {:?} in program mode or with an error showing",
                v.run.state()
            ));
        }
        Ok(Calculator {
            stack: v.stack,
            memory: v.memory,
            matrices: v.matrices,
            flags: v.flags,
            parser: v.parser,
            entry: v.entry,
            notation: v.notation,
            radix_mark: v.radix_mark,
            angle: v.angle,
            error: v.error,
            rng: v.rng,
            program: v.program,
            program_mode: v.program_mode,
            overlay: v.overlay,
            run: v.run,
            returns: v.returns,
            solver: v.solver,
            integrator: v.integrator,
            digits: v.digits,
            held: None,
            internal_errors: InternalErrors::default(),
        })
    }
}

/// Checks that a SOLVE or ∫ in progress (`run` holds its `in_program` flag and entry line)
/// agrees with the markers on the return stack: exactly one marker if there is one and
/// none otherwise, a return line under it for a program line, and a label at the line
/// where the function starts.
#[cfg(feature = "serde")]
fn check_iteration(
    entries: &[Return],
    program: &Program,
    what: &str,
    marker: Return,
    run: Option<(bool, usize)>,
) -> Result<(), String> {
    let markers = entries.iter().filter(|r| **r == marker).count();
    if markers != usize::from(run.is_some()) {
        return Err(format!(
            "{markers} {what} markers on the return stack but a {what} is {}",
            if run.is_some() {
                "in progress"
            } else {
                "not in progress"
            }
        ));
    }
    if let Some((in_program, entry)) = run {
        let at = entries.iter().rposition(|r| *r == marker);
        let below = at
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| entries.get(i));
        if in_program && !matches!(below, Some(Return::Line(_))) {
            return Err(format!(
                "a {what} run as a program line needs its return line under the marker"
            ));
        }
        if !matches!(program.line(entry), Some(Op::Label(_))) {
            return Err(format!(
                "the {what} function starts at line {entry}, not a label"
            ));
        }
    }
    Ok(())
}

impl Calculator {
    /// Creates a calculator in its initial state.
    ///
    /// The stack, registers and flags are clear, program memory is empty, and the
    /// calculator is in Run mode with `FIX 4` and `DEG`. This is also the [`Default`]
    /// value.
    pub fn new() -> Self {
        Calculator::default()
    }

    /// Returns how many times a bug in the emulator was caught and worked around.
    ///
    /// A count above 0 means that a displayed or stored number may be wrong. It never
    /// comes from a mistake by the user, which shows as an [`Error`] on the display. A
    /// front end can use it to show a warning or to offer to report the bug.
    ///
    /// The count starts at 0 when the calculator is created or deserialized, and
    /// [`Calculator::clear_internal_errors`] resets it. It covers what happens inside the
    /// methods of `Calculator`, but not functions of [`math`] or methods of [`Real`] that
    /// are called directly. In debug builds the emulator panics at such a bug instead of
    /// counting it.
    pub fn internal_errors(&self) -> u32 {
        self.internal_errors.get()
    }

    /// Resets the count of [`Calculator::internal_errors`] to 0.
    pub fn clear_internal_errors(&mut self) {
        self.internal_errors.clear();
    }

    /// Runs `f` and adds the invariant fallbacks it took on this thread to this
    /// calculator's count.
    ///
    /// Public methods call this once, around a private implementation, so that a method
    /// that calls another is counted once.
    fn counting<R>(&self, f: impl FnOnce(&Self) -> R) -> R {
        let before = invariant::fallback_count();
        let result = f(self);
        self.add_fallbacks_since(before);
        result
    }

    /// Like [`Calculator::counting`], for a method that changes the calculator.
    fn counting_mut<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let before = invariant::fallback_count();
        let result = f(self);
        self.add_fallbacks_since(before);
        result
    }

    /// Adds the fallbacks taken on this thread since the counter read `before`.
    fn add_fallbacks_since(&self, before: u32) {
        self.internal_errors
            .add(invariant::fallback_count().wrapping_sub(before));
    }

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
    /// calls [`Calculator::hold_timeout`], or leaves that to [`Driver`].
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
    /// The calculator has no clock, so the caller measures the time. [`Driver`] does it
    /// for a front end.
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
    fn key_down(&mut self, key: Key, hold: bool) {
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
    pub fn display(&self) -> Display {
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

    fn format_impl(&self, value: Value) -> String {
        match value {
            Value::Number(x) => self
                .radix_mark
                .apply(display::format_real(x, self.notation)),
            Value::Matrix(name) => {
                let m = self.matrices.get(name);
                display::descriptor_text(name, m.rows(), m.cols(), m.is_lu())
            }
        }
    }

    fn display_impl(&self) -> Display {
        let mark = self.radix_mark;
        let text = if let Some(e) = self.error {
            format!(" Error {:>2}", e.number())
        } else if self.run_state() == RunState::Running {
            "running".to_string()
        } else if let Some(d) = self.held.as_ref().and_then(|h| h.deferred.as_ref()) {
            if d.cancelled {
                "null".to_string()
            } else {
                // A matrix descriptor has no `.` or `,`, so the mark leaves it alone.
                mark.apply(d.text.clone())
            }
        } else if self.held.as_ref().is_some_and(|h| h.shows_line) {
            let line = self.program.current();
            mark.apply(display::program_line_text(line, self.program.current_op()))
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
            let line = self.program.current();
            mark.apply(display::program_line_text(line, self.program.current_op()))
        } else if let Some(entry) = &self.entry {
            mark.apply(entry.text())
        } else {
            self.format_impl(self.stack.x_value())
        };
        let prefix = self.parser.prefix();
        let timed_out = self
            .held
            .as_ref()
            .and_then(|h| h.deferred.as_ref())
            .is_some_and(|d| d.cancelled);
        // The firmware lights no annunciator while it shows `null` (measured on the HP-15C
        // ROM in a simulator, 2026-12-14, with USER, RAD, GRAD and complex mode on).
        let annunciators = if self.error.is_none() && timed_out {
            Annunciators::default()
        } else {
            Annunciators {
                user: self.parser.user_mode(),
                f: prefix == Prefix::F || self.parser.awaiting_gold_argument(),
                g: prefix == Prefix::G,
                rad: self.angle == AngleMode::Rad,
                grad: self.angle == AngleMode::Grad,
                complex: self.flags.complex(),
                prgm: self.program_mode,
                ..Annunciators::default()
            }
        };
        Display {
            text,
            blinking: self.flags.overflow(),
            annunciators,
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
    ///     Some(Pending::Store { arith: Some(ArithOp::Add), dot: true })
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
    /// Flag 9 is set by an overflow and makes the display blink ([`Display::blinking`]).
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
        self.counting(|c| c.flags.get(n.get()).or_invariant(false))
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
    /// A [`Reg`] names R0 to R9, R.0 to R.9 and I. For R20 to R65 use
    /// [`Calculator::register_by_number`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest allocated
    /// one ([`Calculator::highest_register`]). I, R0 and R1 always exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Reg, Value};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("7 STO TAN")?; // STO I
    /// assert_eq!(calc.register(Reg::I), Ok(Value::Number(7_u8.into())));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn register(&self, reg: Reg) -> Result<Value, Error> {
        self.counting(|c| c.register_impl(reg))
    }

    fn register_impl(&self, reg: Reg) -> Result<Value, Error> {
        self.memory.get_value(reg)
    }

    /// Returns the contents of a data register, given the number that `(i)` uses for it.
    ///
    /// Numbers 0 to 9 are R0 to R9, 10 to 19 are R.0 to R.9, and 20 to 65 are R20 to R65.
    /// [`Reg::indirect_name`] gives the name for a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if `n` is above the highest allocated register
    /// ([`Calculator::highest_register`]), which is at most 65.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Error, Value};
    ///
    /// let mut calc = Calculator::new();
    /// assert_eq!(calc.register_by_number(20), Err(Error::ImproperRegister));
    ///
    /// // 30 DIM (i) allocates R0 to R30. Then 20 STO I, 7 STO (i) stores 7 in R20.
    /// calc.press_keys("3 0 f SIN COS 2 0 STO TAN 7 STO COS")?;
    /// assert_eq!(calc.highest_register(), 30);
    /// assert_eq!(calc.register_by_number(20), Ok(Value::Number(7_u8.into())));
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn register_by_number(&self, n: u8) -> Result<Value, Error> {
        self.memory.read(Slot::Number(n))
    }

    /// Returns the number of the highest allocated data register, from 1 to 65.
    ///
    /// It starts at 19, which is R.9, and `DIM (i)` changes it. The numbers are those of
    /// [`Calculator::register_by_number`].
    pub fn highest_register(&self) -> u8 {
        self.counting(|c| c.highest_register_impl())
    }

    fn highest_register_impl(&self) -> u8 {
        self.memory.highest()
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

    /// Returns the whole program as text, in the [program text
    /// format](crate#program-text).
    ///
    /// An empty program gives only the header comment. [`Calculator::load_program`] reads
    /// the text back.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RunState};
    ///
    /// // Key in LBL A, x², RTN in program mode.
    /// let mut calc = Calculator::new();
    /// calc.press_keys("g R/S f SST sqrt g sqrt g GSB g R/S")?;
    /// let text = calc.save_program();
    /// assert_eq!(
    ///     text,
    ///     "# HP-15C program: 3 lines, 3 bytes\n\
    ///      001-42,21,11  # LBL A\n\
    ///      002-   43 11  # x²\n\
    ///      003-   43 32  # RTN\n"
    /// );
    ///
    /// // Load it into another calculator and run it: 5 f A squares 5.
    /// let mut other = Calculator::new();
    /// other.load_program(&text)?;
    /// other.press_keys("5 f sqrt")?;
    /// while other.step(1000) != RunState::Stopped {}
    /// assert_eq!(other.display().text, "25.0000");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn save_program(&self) -> String {
        self.counting(|c| c.save_program_impl())
    }

    fn save_program_impl(&self) -> String {
        program_text::save(self.program.lines())
    }

    /// Replaces the program with the one in `text`, in the [program text
    /// format](crate#program-text).
    ///
    /// The current line becomes 000. A running or paused program stops, pending
    /// subroutine returns are cleared, and a SOLVE or ∫ in progress is dropped. A key
    /// held with [`Calculator::hold`] is let go without running the operation that
    /// waited for its release, so [`Calculator::is_held`] is `false` afterwards and
    /// [`Calculator::release`] does nothing. The stack, registers, flags, program mode
    /// and USER mode do not change.
    ///
    /// # Errors
    ///
    /// Returns a [`ProgramTextError`] for the first line of `text` that cannot be read,
    /// or where the program no longer fits in memory next to the data registers, the
    /// matrices and the imaginary stack. Nothing changes in that case.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// // Line numbers and comments are optional.
    /// calc.load_program("43 11  # x²\n43 32")?;
    /// assert_eq!(calc.program_lines().len(), 2);
    ///
    /// let error = calc.load_program("43 11\n99").unwrap_err();
    /// assert_eq!(error.to_string(), "line 2: unknown keycode 99");
    /// // The first program is still there.
    /// assert_eq!(calc.program_lines().len(), 2);
    /// # Ok::<(), hp15c_core::ProgramTextError>(())
    /// ```
    pub fn load_program(&mut self, text: &str) -> Result<(), ProgramTextError> {
        self.counting_mut(|c| c.load_program_impl(text))
    }

    fn load_program_impl(&mut self, text: &str) -> Result<(), ProgramTextError> {
        // Loading drops a SOLVE or ∫ in progress, so its registers do not count.
        let pool = PoolUsage {
            iteration_registers: 0,
            ..self.pool()
        };
        let lines = program_text::load(text, pool)?;
        self.program.replace_lines(lines);
        if self.held.take().is_some() {
            self.overlay = Overlay::None;
        }
        self.clear_returns();
        if let Some(entry) = &mut self.entry {
            entry.set_from_program(false);
        }
        if self.run != Run::Stopped {
            self.stop();
        }
        Ok(())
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

    fn memory_status_impl(&self) -> MemoryStatus {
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
        self.notation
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
    fn execute(&mut self, op: Op) -> Result<bool, Error> {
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
    fn pool(&self) -> PoolUsage {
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
    fn check_matrix_room(&self, name: MatrixName, len: usize) -> Result<(), Error> {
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
    fn end_entry(&mut self) {
        if let Some(entry) = self.entry.take()
            && entry.value_checked().overflow
        {
            self.flags.set_overflow(true);
        }
    }

    /// Performs the effect of an op on the stack, registers, flags and settings.
    ///
    /// Apart from [`Stack::push`] enabling stack lift when it puts a number in X, it leaves
    /// the lift flag to [`Calculator::execute`], which sets it from [`Op::lift_effect`].
    fn apply(&mut self, op: Op) -> Result<bool, Error> {
        let mut skip = false;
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
            Op::ClearPrefix => {
                if !self.program_mode {
                    self.overlay = Overlay::Mantissa;
                }
            }
            Op::Enter => self.stack.enter(),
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
                    let z = self.checked(result);
                    self.stack.complex_binary_result(z.re, z.im);
                } else {
                    let result = self.arith(a, y, x)?;
                    self.stack.binary_result(result);
                }
            }
            Op::SwapXY => self.stack.swap_xy(),
            Op::RollDown => self.stack.roll_down(),
            Op::RollUp => self.stack.roll_up(),
            Op::ClearX => self.stack.clear_x(),
            Op::LastX => self.stack.recall_last_x(),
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
                let stored = self.read_place(place)?.number()?;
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
                    Place::Element { .. } => Value::Number(self.stack.z_value().number()?),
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
                let recalled = self.read_place(place)?.number()?;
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
            Op::SetFlag(flag) => {
                let n = self.flag_number(flag)?;
                self.put_flag(n, true)?;
            }
            Op::ClearFlag(flag) => {
                let n = self.flag_number(flag)?;
                self.put_flag(n, false)?;
            }
            Op::TestFlag(flag) => skip = !self.flag_is_set(flag)?,
            Op::Test(test) => skip = !self.test_holds(test)?,
            Op::Dim(DimArg::Registers) => {
                let x = self.stack.number_x()?.trunc();
                let dd = if x.is_negative() || x.is_zero() {
                    1
                } else {
                    x.to_integer()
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
            Op::Format(kind, FormatArg::Indirect) => {
                let i = self.memory.index_value().number()?.trunc();
                // Below 0 the display shows 0 digits, but ∫ counts down to -6 (p. 247).
                let signed = if i.is_negative() {
                    (-i).to_integer()
                        .and_then(|n| i8::try_from(n.min(6)).ok())
                        .map_or(MIN_DIGITS, |n| -n)
                } else {
                    i.to_integer()
                        .and_then(|n| i8::try_from(n.min(9)).ok())
                        .unwrap_or(MAX_DIGITS)
                };
                self.digits = DigitCount::new(signed);
                let digits = Digit::saturating(u8::try_from(signed).unwrap_or(0));
                self.notation = Notation { kind, digits };
            }
            Op::GotoLine(n) => {
                self.program.go_to(usize::from(n))?;
                self.clear_returns();
            }
            Op::ProgramMode => self.program_mode = !self.program_mode,
            Op::BackStep => self.program.step_back(),
            Op::MemoryStatus => self.overlay = Overlay::Memory,
            Op::ClearProgram => {
                self.program.rewind();
                self.clear_returns();
            }
            Op::UserMode => self.parser.toggle_user(),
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
            // Branching, stopping and pausing are done by `press_op` and the executor.
            Op::Label(_)
            | Op::Gto(_)
            | Op::Gsb(_)
            | Op::Solve(_)
            | Op::Integrate(_)
            | Op::Rtn
            | Op::RunStop
            | Op::Pause
            | Op::SingleStep => {}
            Op::ClearReg => {
                self.memory.clear();
            }
            Op::Format(kind, FormatArg::Number(digits)) => {
                self.set_notation(Notation { kind, digits });
            }
            Op::SetAngle(mode) => self.angle = mode,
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
                    let z = self.checked(result?);
                    self.stack.complex_unary_result(z.re, z.im);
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
                    let z = self.checked(result?);
                    self.stack.complex_binary_result(z.re, z.im);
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
            Op::ToPolar if self.flags.complex() => {
                let z = math::complex::Complex::new(self.stack.number_x()?, self.imaginary_x());
                let result = math::complex::to_polar(z, self.angle)?;
                let z = self.checked(result);
                self.stack.complex_unary_result(z.re, z.im);
            }
            Op::ToRect if self.flags.complex() => {
                let z = math::complex::Complex::new(self.stack.number_x()?, self.imaginary_x());
                let result = math::complex::to_rect(z, self.angle)?;
                let z = self.checked(result);
                self.stack.complex_unary_result(z.re, z.im);
            }
            Op::ToPolar => {
                let (x, y) = (self.stack.number_x()?, self.stack.number_y()?);
                let polar = math::conv::to_polar(x, y, self.angle)?;
                let (r, theta) = self.checked(polar);
                self.stack.pair_result(r, theta);
            }
            Op::ToRect => {
                let (r, theta) = (self.stack.number_x()?, self.stack.number_y()?);
                let rect = math::conv::to_rect(r, theta, self.angle)?;
                let (x, y) = self.checked(rect);
                self.stack.pair_result(x, y);
            }
            Op::Pi => self.stack.push(math::sci::pi()),
            Op::Random => {
                let value = self.rng.next_value();
                self.stack.push(value);
            }
            Op::StoRandom => self.rng.reseed(self.stack.number_x()?),
            Op::RclRandom => self.stack.push(self.rng.current()),
            Op::Stat(s) => self.statistics(s)?,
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
            Op::BackStep => self.program.step_back(),
            Op::GotoLine(n) => {
                self.program.go_to(usize::from(n))?;
                self.clear_returns();
            }
            Op::ClearProgram => {
                self.program.clear();
                self.clear_returns();
            }
            Op::MemoryStatus => self.overlay = Overlay::Memory,
            Op::UserMode => self.parser.toggle_user(),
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

    /// Returns the integer part of |I|, or `u64::MAX` for values of 11 or more digits.
    fn index_magnitude(&self) -> Result<u64, Error> {
        Ok(self
            .memory
            .index_value()
            .number()?
            .abs()
            .trunc()
            .to_integer()
            .unwrap_or(u64::MAX))
    }

    /// Returns the matrix whose descriptor I holds.
    fn index_matrix(&self) -> Result<MatrixName, Error> {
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
    fn dimension_matrix(&mut self, name: MatrixName) -> Result<(), Error> {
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
    fn recall_dimensions(&mut self, name: MatrixName) {
        let m = self.matrices.get(name);
        let (rows, cols) = (count_to_real(m.rows()), count_to_real(m.cols()));
        self.stack.push(rows);
        self.stack.push(cols);
    }

    /// The row or column number an element index register holds: the absolute value of
    /// the integer part of the number, which is 0 when it is too large to be a position.
    fn element_number(value: Value) -> Result<usize, Error> {
        let x = value.number()?.trunc().abs();
        Ok(x.to_integer()
            .map_or(0, |n| usize::try_from(n).unwrap_or(0)))
    }

    /// Returns the element of `matrix` at `row` and `column`, counted from 1.
    fn element(&self, matrix: MatrixName, row: usize, column: usize) -> Result<Place, Error> {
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
    /// Fails with [`Error::ImproperMatrixOperation`] if R0 or R1 holds a descriptor and
    /// with [`Error::ImproperRegister`] if the matrix has no such element.
    fn element_by_registers(&self, matrix: MatrixName) -> Result<Place, Error> {
        let row = Self::element_number(self.memory.read(Slot::Number(0))?)?;
        let column = Self::element_number(self.memory.read(Slot::Number(1))?)?;
        self.element(matrix, row, column)
    }

    /// The element `arg` names at the row in Y and the column in X.
    ///
    /// For `(i)` with a number in I there is no matrix: the place is the register (i)
    /// names, as for `STO (i)` and `RCL (i)`, and the row in Y and the column in X are
    /// ignored, even if they hold descriptors (measured on an original HP-15C, 2026-12-09
    /// and, for descriptors, 2026-12-12, check 54 in `docs/checks-round3.md`).
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperMatrixOperation`] if a matrix is named, by `arg` or by
    /// a descriptor in I, and X or Y holds a descriptor. Fails with
    /// [`Error::ImproperRegister`] if the matrix has no such element or, for a number in
    /// I, |I| is above 65.
    fn element_by_stack(&self, arg: ElementArg) -> Result<Place, Error> {
        let matrix = match arg {
            ElementArg::Matrix(name) => name,
            ElementArg::Indirect => match self.memory.index_value() {
                Value::Matrix(name) => name,
                Value::Number(_) => return self.resolve(RegArg::Indirect),
            },
        };
        let row = Self::element_number(self.stack.y_value())?;
        let column = Self::element_number(self.stack.x_value())?;
        self.element(matrix, row, column)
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
    fn resolve(&self, arg: RegArg) -> Result<Place, Error> {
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
    fn read_place(&self, place: Place) -> Result<Value, Error> {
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
    /// one, and with [`Error::ImproperMatrixOperation`] for a descriptor stored in a matrix
    /// element, which holds numbers only. *Unverified.*
    fn write_place(&mut self, place: Place, value: Value) -> Result<(), Error> {
        match place {
            Place::Slot(slot) => self.memory.write(slot, value),
            Place::Element {
                matrix,
                row,
                column,
            } => {
                if self
                    .matrices
                    .set_element(matrix, row, column, value.number()?)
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
    /// to 1 with its fraction kept (see `restart_count`), as are both registers after the last
    /// element; the register that does not move is left as it is (measured on the HP-15C
    /// ROM in a simulator, 2026-12-14).
    fn advance_indices(&mut self, place: Place) -> Result<bool, Error> {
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
        let row_register = self.memory.read(Slot::Number(0))?.number()?;
        let column_register = self.memory.read(Slot::Number(1))?.number()?;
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
    fn flag_number(&self, arg: FlagArg) -> Result<u8, Error> {
        match arg {
            FlagArg::Number(n) => Ok(n.get()),
            FlagArg::Indirect => u8::try_from(self.index_magnitude()?)
                .ok()
                .filter(|&n| n <= 9)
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
    fn flag_is_set(&self, arg: FlagArg) -> Result<bool, Error> {
        self.flags.get(self.flag_number(arg)?)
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
    fn loop_step(&mut self, reg: RegArg, increment: bool) -> Result<bool, Error> {
        let place = self.resolve(reg)?;
        let control = self.read_place(place)?.number()?;
        let counter = control.trunc();
        let fraction = control.abs().fract();
        // The first five digits after the point as an integer, from 0 to 99999. Later
        // digits are kept in the register but do not affect the limit or the step. The
        // fraction is below 1 and the product is exact, so `to_integer` cannot fail.
        let digits = fraction
            .times(Real::from(100_000_u32))
            .value
            .trunc()
            .to_integer()
            .ok_or(Error::ImproperMath)?;
        let limit = Real::from_scaled(false, digits / 100, 0);
        let step = Real::from_scaled(false, (digits % 100).max(1), 0);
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
    fn statistics(&mut self, op: StatFn) -> Result<(), Error> {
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
        let x = xv.number()?;
        let compares_y = matches!(
            test,
            Test::XLeY | Test::XEqY | Test::XNeY | Test::XGtY | Test::XLtY | Test::XGeY
        );
        let y = if compares_y { yv.number()? } else { Real::ZERO };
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
    fn checked<T>(&mut self, result: Arith<T>) -> T {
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
        let result = match op {
            ArithOp::Add => a.plus(b),
            ArithOp::Sub => a.minus(b),
            ArithOp::Mul => a.times(b),
            ArithOp::Div => a.divided_by(b)?,
        };
        Ok(self.checked(result))
    }
}

/// Where `STO`, `RCL`, `x⇄`, `ISG` and `DSE` read and write: a register or a matrix
/// element whose row and column are known to be inside the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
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
    x.trunc()
        .to_integer()
        .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX))
}

/// A row or column count as a number.
fn count_to_real(n: usize) -> Real {
    Real::from_scaled(false, u64::try_from(n).or_invariant(u64::MAX), 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;

    fn real(n: u32) -> Real {
        Real::from(n)
    }

    fn slot(n: u8) -> RegArg {
        RegArg::Direct(Reg::numbered(Digit::new(n).unwrap()))
    }

    /// `format` gives the display's text for X whatever X holds: each display format, a
    /// number too large for FIX, the overflow value, a descriptor with and without LU
    /// dashes, and either radix mark. It also formats imaginary X as `f (i)` shows it.
    #[test]
    fn format_matches_the_display_of_x() {
        let cases = [
            "1 2 3 4 . 5 ENTER",
            "f 8 3 2 ENTER",
            "f 9 2 1 2 3 4 5 ENTER",
            "1 EEX 1 2 ENTER",
            "1 CHS EEX CHS 5 ENTER",
            "9 . 9 9 9 9 9 EEX 9 9 ENTER 1 0 *",
            "2 ENTER 2 f SIN sqrt RCL CHS sqrt",
            "2 ENTER 2 f SIN sqrt f EEX ex RCL CHS sqrt f CHS 9 RCL CHS ex",
        ];
        for swap in [false, true] {
            for keys in cases {
                let mut c = Calculator::new();
                if swap {
                    c.swap_digit_separators();
                }
                c.press_keys(keys).unwrap();
                assert_eq!(
                    c.format(c.stack(StackRegister::X)),
                    c.display().text,
                    "{keys}, swap {swap}"
                );
            }
        }

        let mut c = Calculator::new();
        c.press_keys("1 ENTER 2 . 5 f TAN").unwrap();
        let imaginary = c.imaginary_stack().map(|i| i.x()).unwrap();
        c.press_keys("f COS").unwrap();
        assert_eq!(c.format(Value::Number(imaginary)), c.display().text);
        assert_eq!(c.display().text, "2.5000");
    }

    /// Check 40 in docs/checks-round3.md, measured on an original HP-15C (2026-12-12): a
    /// two-field line with a `.n` register puts the point on the joining blank cell, and
    /// a three-field line keeps the point in the blank cell of its own field.
    #[test]
    fn dotted_register_in_a_two_field_line() {
        let mut c = Calculator::new();
        c.press_keys("g R/S STO . 3").unwrap();
        assert_eq!(c.display().text, "001-  44 .3");
        c.press_keys("STO + . 3").unwrap();
        assert_eq!(c.display().text, "002-44,40, .3");
        c.press_keys("RCL + . 4").unwrap();
        assert_eq!(c.display().text, "003-45,40, .4");
        c.press_keys("BSP").unwrap();
        c.swap_digit_separators();
        assert_eq!(c.display().text, "002-44.40. ,3");
        c.press_keys("BSP BSP STO . 3").unwrap();
        assert_eq!(c.display().text, "001-  44 ,3");
        // The program text keeps the Handbook format.
        assert!(c.save_program().contains("001-   44 .3"));
    }

    #[test]
    fn program_lines_follow_the_digit_separators() {
        let mut c = Calculator::new();
        c.press_keys("g R/S f SST sqrt").unwrap();
        assert_eq!(c.display().text, "001-42,21,11");
        c.swap_digit_separators();
        assert_eq!(c.display().text, "001-42.21.11");
        // Measured on an original HP-15C (2026-12-09), check 6b.
        c.press_keys("f SST . 2").unwrap();
        assert_eq!(c.display().text, "002-42.21. ,2");
        // The program text does not depend on the convention.
        let swapped = c.save_program();
        c.swap_digit_separators();
        assert_eq!(c.save_program(), swapped);
        assert!(swapped.contains("001-42,21,11"));
    }

    #[test]
    fn pending_names_every_waiting_instruction() {
        let add = Some(ArithOp::Add);
        let table: Vec<(&str, Pending)> = vec![
            (
                "STO",
                Pending::Store {
                    arith: None,
                    dot: false,
                },
            ),
            (
                "STO .",
                Pending::Store {
                    arith: None,
                    dot: true,
                },
            ),
            (
                "STO +",
                Pending::Store {
                    arith: add,
                    dot: false,
                },
            ),
            (
                "STO + .",
                Pending::Store {
                    arith: add,
                    dot: true,
                },
            ),
            (
                "STO -",
                Pending::Store {
                    arith: Some(ArithOp::Sub),
                    dot: false,
                },
            ),
            (
                "STO *",
                Pending::Store {
                    arith: Some(ArithOp::Mul),
                    dot: false,
                },
            ),
            (
                "STO /",
                Pending::Store {
                    arith: Some(ArithOp::Div),
                    dot: false,
                },
            ),
            (
                "RCL",
                Pending::Recall {
                    arith: None,
                    dot: false,
                },
            ),
            (
                "RCL .",
                Pending::Recall {
                    arith: None,
                    dot: true,
                },
            ),
            (
                "RCL + .",
                Pending::Recall {
                    arith: add,
                    dot: true,
                },
            ),
            ("STO g", Pending::StoreRowCol),
            ("RCL g", Pending::RecallRowCol),
            ("STO CHS", Pending::StoreMatrix),
            ("RCL CHS", Pending::RecallMatrix),
            ("f SIN", Pending::Dim),
            // Checks 41 and 65: the key after the f of GTO is handled as if it followed an f.
            ("GTO f SIN", Pending::Dim),
            ("GTO f CHS", Pending::Matrix),
            ("RCL SIN", Pending::RecallDim),
            ("f CHS", Pending::Matrix),
            ("f EEX", Pending::Result),
            ("f GTO", Pending::Hyp),
            ("g GTO", Pending::HypInverse),
            ("f 7", Pending::Notation(FormatKind::Fix)),
            ("f 8", Pending::Notation(FormatKind::Sci)),
            ("f 9", Pending::Notation(FormatKind::Eng)),
            ("GTO", Pending::Goto { dot: false }),
            ("GTO .", Pending::Goto { dot: true }),
            ("GSB", Pending::Gosub { dot: false }),
            ("GSB .", Pending::Gosub { dot: true }),
            (
                "GTO CHS",
                Pending::GotoLine {
                    digits: 0,
                    value: 0,
                },
            ),
            (
                "GTO CHS 1",
                Pending::GotoLine {
                    digits: 1,
                    value: 1,
                },
            ),
            (
                "GTO CHS 1 2",
                Pending::GotoLine {
                    digits: 2,
                    value: 12,
                },
            ),
            ("f SST", Pending::Label { dot: false }),
            ("f SST .", Pending::Label { dot: true }),
            ("f /", Pending::Solve { dot: false }),
            ("f / .", Pending::Solve { dot: true }),
            ("f *", Pending::Integrate { dot: false }),
            ("f * .", Pending::Integrate { dot: true }),
            ("g -", Pending::Test),
            ("g 4", Pending::SetFlag),
            ("g 5", Pending::ClearFlag),
            ("g 6", Pending::IsFlagSet),
            ("f 4", Pending::Exchange { dot: false }),
            ("f 4 .", Pending::Exchange { dot: true }),
            ("f 5", Pending::Dse { dot: false }),
            ("f 5 .", Pending::Dse { dot: true }),
            ("f 6", Pending::Isg { dot: false }),
            ("f 6 .", Pending::Isg { dot: true }),
            // The f after an instruction is not part of it.
            (
                "STO f",
                Pending::Store {
                    arith: None,
                    dot: false,
                },
            ),
        ];
        for program_mode in [false, true] {
            for (keys, expected) in &table {
                let mut c = Calculator::new();
                if program_mode {
                    c.press_keys("g R/S").unwrap();
                }
                c.press_keys(keys).unwrap();
                assert_eq!(c.pending(), Some(*expected), "{keys}, P/R {program_mode}");
            }
        }
    }

    #[test]
    fn pending_is_none_when_nothing_waits() {
        for program_mode in [false, true] {
            let mut c = Calculator::new();
            if program_mode {
                c.press_keys("g R/S").unwrap();
            }
            assert_eq!(c.pending(), None);
            for keys in [
                "f",
                "g",
                "STO 1",
                "STO + 1",
                "GTO CHS 1 2 3",
                "f 7 2",
                "STO ON",
                "f GTO ON",
                "STO SIN",
                "f GTO ENTER",
                "STO BSP",
            ] {
                let mut c = Calculator::new();
                if program_mode {
                    c.press_keys("g R/S").unwrap();
                }
                c.press_keys(keys).unwrap();
                assert_eq!(c.pending(), None, "{keys}, P/R {program_mode}");
            }
        }
    }

    #[test]
    fn loop_step_reports_skip_condition() {
        let mut c = Calculator::new();
        // ISG: 0.00602 -> 2.00602 -> ... -> 8.00602 skips (8 > 6).
        c.memory
            .set(Reg::numbered(Digit::D1), Real::from_scaled(false, 602, -5))
            .unwrap();
        let skips: Vec<bool> = (0..4)
            .map(|_| c.loop_step(slot(1), true).unwrap())
            .collect();
        assert_eq!(skips, [false, false, false, true]);
        // DSE: 6.00002 -> 4 -> 2 -> 0 skips (0 <= 0).
        c.memory
            .set(
                Reg::numbered(Digit::D1),
                Real::from_scaled(false, 600_002, -5),
            )
            .unwrap();
        let skips: Vec<bool> = (0..3)
            .map(|_| c.loop_step(slot(1), false).unwrap())
            .collect();
        assert_eq!(skips, [false, false, true]);
        // Digits beyond yy do not change the limit (10) or the step (2).
        c.memory
            .set(
                Reg::numbered(Digit::D1),
                Real::from_scaled(false, 10_021, -6),
            )
            .unwrap();
        assert_eq!(c.loop_step(slot(1), true), Ok(false));
        assert_eq!(
            c.memory.get(Reg::numbered(Digit::D1)),
            Ok(Real::from_scaled(false, 2_010_021, -6))
        );
        // A missing register fails and changes nothing.
        c.memory.resize(1).unwrap();
        assert_eq!(c.loop_step(slot(5), true), Err(Error::ImproperRegister));
    }

    #[test]
    fn flag_test_reports_flag() {
        let mut c = Calculator::new();
        assert_eq!(c.flag_is_set(FlagArg::Number(Digit::D3)), Ok(false));
        c.flags.put(3, true).unwrap();
        assert_eq!(c.flag_is_set(FlagArg::Number(Digit::D3)), Ok(true));
        c.memory.set(Reg::I, real(3)).unwrap();
        assert_eq!(c.flag_is_set(FlagArg::Indirect), Ok(true));
        c.memory.set(Reg::I, real(10)).unwrap();
        assert_eq!(c.flag_is_set(FlagArg::Indirect), Err(Error::ImproperFlag));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_bad_register_count() {
        let c = Calculator::new();
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok());
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let registers = value["memory"]["registers"].as_array_mut().unwrap();
        registers.resize(67, serde_json::to_value(Real::ZERO).unwrap());
        assert!(serde_json::from_value::<Calculator>(value).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn calculator_round_trips_with_program() {
        let mut c = Calculator::new();
        c.press_keys("g R/S 2 ENTER 3 + g SST g RCL").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
        assert!(back.is_program_mode());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn digit_separators_round_trip() {
        let mut c = Calculator::new();
        c.press_keys("1 2 3 4 5 ENTER").unwrap();
        c.swap_digit_separators();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.radix_mark(), RadixMark::Comma);
        assert_eq!(back.display().text, "12.345,0000");
        c.swap_digit_separators();
        assert_ne!(back, c);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_bad_program_state() {
        let mut c = Calculator::new();
        // dd = 64 takes 63 pool registers, and one line takes the last one.
        c.press_keys("6 4 f SIN COS g R/S 1 g R/S").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok());
        let line = "{\"Digit\":1}";
        assert!(json.contains(line));
        // Eight bytes need 2 registers, but only 1 is free.
        let eight = [line; 8].join(",");
        let too_big = json.replace(line, &eight);
        assert!(serde_json::from_str::<Calculator>(&too_big).is_err());
        // A line that is not programmable, a field out of range, a current line past
        // the end, and more than 448 bytes.
        for bad in [
            "\"Backspace\"",
            "{\"Digit\":12}",
            "{\"Format\":[\"Fix\",{\"Number\":10}]}",
        ] {
            let json = json.replace(line, bad);
            assert!(serde_json::from_str::<Calculator>(&json).is_err(), "{bad}");
        }
        let past_end = json.replace("\"current\":1", "\"current\":2");
        assert_ne!(past_end, json);
        assert!(serde_json::from_str::<Calculator>(&past_end).is_err());
        let mut c = Calculator::new();
        c.press_keys("1 f SIN COS").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        let huge = json.replace(
            "\"lines\":[]",
            &format!("\"lines\":[{}]", [line; 449].join(",")),
        );
        assert_ne!(huge, json);
        assert!(serde_json::from_str::<Calculator>(&huge).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn complex_stack_round_trips_and_is_checked() {
        let mut c = Calculator::new();
        c.press_keys("3 ENTER 4 f TAN").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
        assert!(back.is_complex_mode());
        assert_eq!(back.imaginary_stack().unwrap().x(), real(4));

        // Flag 8 set, but no imaginary stack.
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value["stack"]["imag"] = serde_json::Value::Null;
        assert!(serde_json::from_value::<Calculator>(value).is_err());

        // Imaginary stack present, but flag 8 clear.
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value["flags"]["bits"][8] = serde_json::Value::Bool(false);
        assert!(serde_json::from_value::<Calculator>(value).is_err());

        // Showing imaginary X outside complex mode.
        let plain = serde_json::to_value(Calculator::new()).unwrap();
        let mut value = plain.clone();
        value["overlay"] = "Imaginary".into();
        assert!(serde_json::from_value::<Calculator>(value).is_err());
        assert!(serde_json::from_value::<Calculator>(plain.clone()).is_ok());

        // Showing the mantissa together with program mode.
        let mut value = plain.clone();
        value["overlay"] = "Mantissa".into();
        assert!(serde_json::from_value::<Calculator>(value.clone()).is_ok());
        value["program_mode"] = true.into();
        assert!(serde_json::from_value::<Calculator>(value).is_err());

        // Showing imaginary X together with program mode.
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value["overlay"] = "Imaginary".into();
        assert!(serde_json::from_value::<Calculator>(value.clone()).is_ok());
        value["program_mode"] = true.into();
        assert!(serde_json::from_value::<Calculator>(value).is_err());

        // The MEM display is allowed in program mode.
        let mut value = plain;
        value["overlay"] = "Memory".into();
        value["program_mode"] = true.into();
        assert!(serde_json::from_value::<Calculator>(value).is_ok());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn matrices_and_descriptors_round_trip() {
        let mut c = Calculator::new();
        // A is 2 × 3 and filled with 5, B is 1 × 2; R4, I and X hold descriptors; the
        // result matrix is C.
        c.press_keys("2 ENTER 3 f SIN sqrt 5 STO CHS sqrt 1 ENTER 2 f SIN ex")
            .unwrap();
        c.press_keys("RCL CHS ex STO 4 STO TAN f EEX 10x RCL CHS sqrt")
            .unwrap();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.stack(StackRegister::X), Value::Matrix(MatrixName::A));
        assert_eq!(back.register(Reg::I).unwrap(), Value::Matrix(MatrixName::B));
        assert_eq!(
            back.register(Reg::numbered(Digit::D4)),
            Ok(Value::Matrix(MatrixName::B))
        );
        assert_eq!(back.result_matrix(), MatrixName::C);
        assert_eq!(back.matrix(MatrixName::A).elements(), [real(5); 6]);
        assert_eq!(back.display().text, "A     2  3");
        // A number is still written as a number, and a descriptor as its letter.
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["memory"]["index"], "B");
        assert!(value["memory"]["registers"][3]["mantissa"].is_number());
        assert_eq!(value["matrices"]["result"], "C");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_a_digit_above_9() {
        let state = serde_json::to_value(Calculator::new()).unwrap();
        let load = |edit: &dyn Fn(&mut serde_json::Value)| {
            let mut value = state.clone();
            edit(&mut value);
            serde_json::from_value::<Calculator>(value)
        };
        let notation = |v: &mut serde_json::Value, n: serde_json::Value| v["notation"] = n;
        assert!(load(&|v| notation(v, serde_json::json!({"kind": "Fix", "digits": 4}))).is_ok());
        let err =
            load(&|v| notation(v, serde_json::json!({"kind": "Fix", "digits": 200}))).unwrap_err();
        assert!(err.to_string().contains("invalid digit 200"), "{err}");
        assert!(load(&|v| notation(v, serde_json::json!({"kind": "Sci", "digits": 10}))).is_err());
        assert!(load(&|v| notation(v, serde_json::json!({"kind": "Eng", "digits": 10}))).is_err());
        for line in [
            serde_json::json!({"Digit": 10}),
            serde_json::json!({"Format": ["Fix", {"Number": 10}]}),
            serde_json::json!({"TestFlag": {"Number": 10}}),
        ] {
            let with = |v: &mut serde_json::Value| {
                v["program"]["lines"] = serde_json::json!([line]);
                v["program"]["current"] = 1.into();
            };
            assert!(load(&with).is_err(), "{line}");
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_checks_the_matrices() {
        let mut c = Calculator::new();
        c.press_keys("2 ENTER 3 f SIN sqrt").unwrap();
        let state = serde_json::to_value(&c).unwrap();
        let load = |edit: &dyn Fn(&mut serde_json::Value)| {
            let mut value = state.clone();
            edit(&mut value);
            serde_json::from_value::<Calculator>(value)
        };
        assert!(load(&|_| {}).is_ok());
        // The number of elements must be rows times columns.
        assert!(load(&|v| v["matrices"]["matrices"][0]["rows"] = 3.into()).is_err());
        assert!(
            load(&|v| v["matrices"]["matrices"][0]["elements"] = serde_json::json!([])).is_err()
        );
        // A register or the stack can hold only the letters A to E.
        assert!(load(&|v| v["stack"]["regs"]["x"] = "E".into()).is_ok());
        assert!(load(&|v| v["stack"]["regs"]["x"] = "F".into()).is_err());
        assert!(load(&|v| v["memory"]["registers"][5] = "B".into()).is_ok());
        // Matrix elements count in the pool: dd = 19 leaves 46 registers, so 6 + 40 fit
        // and 6 + 41 do not.
        let zero = serde_json::to_value(Real::ZERO).unwrap();
        let with_b = |len: usize| {
            let zero = zero.clone();
            move |v: &mut serde_json::Value| {
                v["matrices"]["matrices"][1]["rows"] = len.into();
                v["matrices"]["matrices"][1]["cols"] = 1.into();
                v["matrices"]["matrices"][1]["elements"] =
                    serde_json::Value::Array(vec![zero.clone(); len]);
            }
        };
        assert!(load(&with_b(40)).is_ok());
        assert!(load(&with_b(41)).is_err());
        // Program memory counts too: a 1-byte program takes 1 more register.
        let one_line = |v: &mut serde_json::Value| {
            v["program"]["lines"] = serde_json::json!([{"Digit": 1}]);
            with_b(40)(v);
        };
        assert!(load(&one_line).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn lu_form_shows_two_dashes() {
        let mut c = Calculator::new();
        c.press_keys("2 ENTER 2 f SIN 10x RCL CHS 10x").unwrap();
        let mut state = serde_json::to_value(&c).unwrap();
        // An LU form needs a valid pivot record; an empty one is rejected.
        state["matrices"]["matrices"][2]["lu"] = serde_json::json!([]);
        assert!(serde_json::from_value::<Calculator>(state.clone()).is_err());
        state["matrices"]["matrices"][2]["lu"] = serde_json::json!([1, 1]);
        let c: Calculator = serde_json::from_value(state.clone()).unwrap();
        assert!(c.matrix(MatrixName::C).is_lu());
        assert_eq!(c.display().text, "C--   2  2");
        // Only a square matrix can be in LU form.
        state["matrices"]["matrices"][2]["rows"] = 1.into();
        state["matrices"]["matrices"][2]["elements"] =
            serde_json::to_value(vec![Real::ZERO, Real::ZERO]).unwrap();
        assert!(serde_json::from_value::<Calculator>(state).is_err());
        // Redimensioning and filling clear the flag.
        let mut c = c;
        c.press_keys("5 STO CHS 10x").unwrap();
        assert!(!c.matrix(MatrixName::C).is_lu());
    }

    /// A calculator with an ∫ halted in its function and no register of the pool free: 40
    /// for data (R2 to R41), 1 for the 7 bytes of the program and 23 for the ∫.
    fn full_pool_with_halted_integral() -> Calculator {
        let mut c = Calculator::new();
        // LBL A, R/S, RTN, and four more bytes to fill the program register.
        c.press_keys("g R/S f SST sqrt R/S g GSB ENTER ENTER ENTER ENTER g R/S")
            .unwrap();
        c.press_keys("4 1 f SIN COS 0 ENTER 1 f * sqrt").unwrap();
        assert_eq!(c.step(100), RunState::Stopped);
        assert!(c.integrator.is_some());
        assert_eq!(c.pool().free(), Some(0));
        c
    }

    #[test]
    fn recording_a_line_frees_the_registers_of_a_halted_integral() {
        let mut c = full_pool_with_halted_integral();
        // The eighth byte needs a second program register.
        c.press_keys("g R/S ENTER").unwrap();
        assert_eq!(c.error, None);
        assert!(c.integrator.is_none());
        assert_eq!(c.program_lines().len(), 8);
        assert_eq!(c.pool().free(), Some(22));
    }

    #[test]
    fn loading_a_program_frees_the_registers_of_a_halted_integral() {
        let mut c = full_pool_with_halted_integral();
        // 24 registers are free without the ∫ and the old program, so 168 bytes fit.
        assert_eq!(c.load_program(&"36\n".repeat(168)), Ok(()));
        assert!(c.integrator.is_none());
        assert_eq!(c.pool().free(), Some(0));
        let error = full_pool_with_halted_integral()
            .load_program(&"36\n".repeat(169))
            .unwrap_err();
        assert_eq!(
            error.kind,
            ProgramTextErrorKind::DoesNotFit {
                bytes: 169,
                available: 168
            }
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_counts_the_complex_stack_in_the_pool() {
        // dd = 60 and the complex stack fill the pool exactly.
        let mut c = Calculator::new();
        c.press_keys("6 0 f SIN COS f -").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok());
        // One more data register no longer fits.
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let registers = value["memory"]["registers"].as_array_mut().unwrap();
        registers.push(serde_json::to_value(Real::ZERO).unwrap());
        assert!(serde_json::from_value::<Calculator>(value.clone()).is_err());
        // Without the complex stack it fits.
        value["stack"]["imag"] = serde_json::Value::Null;
        value["flags"]["bits"][8] = serde_json::Value::Bool(false);
        assert!(serde_json::from_value::<Calculator>(value).is_ok());
    }

    /// A fixed-seed xorshift generator, so that a failing walk can be replayed.
    struct Xorshift(u64);

    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        /// A number below `n`.
        fn below(&mut self, n: usize) -> usize {
            usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
        }
    }

    /// The keys that build and use matrices (`f`, `CHS`, `√x`, `eˣ`, `10ˣ`, `RCL`, `STO`,
    /// `÷`, `×`, `1/x`, `EEX`, `SIN`) and the digits.
    fn matrix_keys() -> Vec<Key> {
        let names = [
            "f", "CHS", "sqrt", "ex", "10x", "RCL", "STO", "/", "*", "1/x", "EEX", "SIN", "0", "1",
            "2", "3", "4", "5", "6", "7", "8", "9", "ENTER",
        ];
        names
            .iter()
            .map(|n| Key::ALL.into_iter().find(|k| k.mnemonic() == *n).unwrap())
            .collect()
    }

    /// The parts of the state that a failed operation must leave alone.
    #[derive(PartialEq, Debug)]
    struct Kept {
        stack: Stack,
        memory: Memory,
        matrices: Matrices,
        lines: Vec<Op>,
        notation: Notation,
        angle: AngleMode,
    }

    impl Kept {
        fn of(c: &Calculator) -> Kept {
            Kept {
                stack: c.stack.clone(),
                memory: c.memory.clone(),
                matrices: c.matrices.clone(),
                lines: c.program.lines().to_vec(),
                notation: c.notation,
                angle: c.angle,
            }
        }
    }

    /// A key press that ends with an error displayed leaves the stack (with the lift flag
    /// and the imaginary stack), the registers and I, the matrices, the program lines,
    /// the notation and the angle mode as they were; only flag 9 may differ (ending a
    /// typed number that overflows sets it). `docs/decisions.md` states this as "an
    /// operation that fails leaves the stack and registers unchanged". The walks run
    /// programs in between, but only presses with no program running are checked. One
    /// walk is uniform over the keys, the other starts with matrices and favours the
    /// matrix keys, where most failures arise.
    #[test]
    fn a_keyboard_error_changes_nothing() {
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        let favoured = matrix_keys();
        let mut errors = 0;
        let mut after_matrix_error = 0;
        for walk in 0..60 {
            let matrix_walk = walk % 2 == 1;
            let mut c = Calculator::new();
            if matrix_walk {
                // A is 2 × 2, B is 2 × 3, C is 1 × 1.
                c.press_keys("2 ENTER 2 f SIN sqrt 2 ENTER 3 f SIN ex 1 ENTER 1 f SIN 10x")
                    .unwrap();
            }
            for _ in 0..400 {
                let key = if matrix_walk && rng.below(10) < 8 {
                    favoured[rng.below(favoured.len())]
                } else {
                    Key::ALL[rng.below(39)]
                };
                let checked = c.run == Run::Stopped && c.error.is_none();
                let before = Kept::of(&c);
                c.press(key);
                if checked && c.error.is_some() {
                    assert_eq!(Kept::of(&c), before, "after the key {}", key.mnemonic());
                    errors += 1;
                    after_matrix_error += usize::from(matrix_walk);
                }
                if rng.below(4) == 0 {
                    c.step(rng.below(50));
                }
            }
        }
        assert!(errors > 500, "only {errors} errors were checked");
        assert!(
            after_matrix_error > 100,
            "only {after_matrix_error} in matrix walks"
        );
    }

    #[test]
    fn fallbacks_are_counted_per_calculator() {
        let _guard = crate::invariant::NoPanic::new();
        let mut a = Calculator::new();
        let b = Calculator::new();
        assert_eq!(a.internal_errors(), 0);
        a.counting_mut(|_| {
            let _ = None::<u8>.or_invariant(0);
            let _ = None::<u8>.or_invariant(0);
        });
        assert_eq!(a.internal_errors(), 2);
        assert_eq!(b.internal_errors(), 0);
        a.counting(|_| {
            let _ = None::<u8>.or_invariant(0);
        });
        assert_eq!(a.internal_errors(), 3);
        assert_eq!(b.internal_errors(), 0);
    }

    // Fallbacks cannot be forced through the public API, so this injects one and calls
    // the private implementations.
    #[test]
    fn nested_private_calls_count_once() {
        let _guard = crate::invariant::NoPanic::new();
        let mut c = Calculator::new();
        c.counting_mut(|c| {
            let _ = None::<u8>.or_invariant(0);
            c.key_down(Key::ALL[0], false);
            let _ = c.display_impl();
            let _ = c.memory_status_impl();
        });
        assert_eq!(c.internal_errors(), 1);
        // The public methods add nothing when no fallback is taken.
        c.press(Key::ALL[0]);
        let _ = c.display();
        assert_eq!(c.internal_errors(), 1);
    }

    #[test]
    fn concurrent_adds_are_not_lost() {
        let errors = InternalErrors::default();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..5_000 {
                        errors.add(0);
                    }
                });
            }
            for _ in 0..2 {
                scope.spawn(|| {
                    for _ in 0..5_000 {
                        errors.add(1);
                    }
                });
            }
        });
        assert_eq!(errors.get(), 10_000);
        errors.add(u32::MAX);
        assert_eq!(errors.get(), u32::MAX);
    }

    #[test]
    fn internal_errors_clear_clone_and_equality() {
        let _guard = crate::invariant::NoPanic::new();
        let mut c = Calculator::new();
        c.counting(|_| {
            let _ = None::<u8>.or_invariant(0);
        });
        let copy = c.clone();
        assert_eq!(copy.internal_errors(), 1);
        assert_eq!(copy, Calculator::new());
        c.clear_internal_errors();
        assert_eq!(c.internal_errors(), 0);
        assert_eq!(copy.internal_errors(), 1);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn internal_errors_are_not_saved() {
        let _guard = crate::invariant::NoPanic::new();
        let c = Calculator::new();
        c.counting(|_| {
            let _ = None::<u8>.or_invariant(0);
        });
        assert_eq!(c.internal_errors(), 1);
        let json = serde_json::to_string(&c).unwrap();
        assert!(!json.contains("internal_errors"));
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back.internal_errors(), 0);
    }
}
