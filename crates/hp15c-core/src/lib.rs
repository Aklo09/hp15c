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
//! - [`Lcd`] is what the display shows: the digits and the annunciators.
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

mod apply;
mod digit;
mod direct;
mod display;
mod driver;
mod entry;
mod error;
mod exec;
mod flags;
mod invariant;
mod keyboard;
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
mod persist;
mod program;
mod program_text;
mod stack;
mod storage;
#[cfg(test)]
pub(crate) mod test_util;
mod view;

pub use digit::Digit;
pub use display::{Annunciators, CellMark, Lcd, LcdCell, Notation, RadixMark};
pub use driver::{Driver, Wake};
pub use error::{Error, OutOfRange};
pub use exec::RunState;
pub use keys::{Key, KeyLabels, KeyPosition, ParseKeyError};
pub use listing::Listing;
pub use matrix::{Matrix, MatrixName, Value};
pub use memory::{MemoryStatus, Reg, StorageRegister};
pub use number::{Arith, ParseRealError, Real};
pub use op::{
    AngleMode, ArithOp, DimArg, DyadicFn, ElementArg, FlagArg, FormatArg, FormatKind, Label,
    LiftEffect, LineNumber, MatrixFn, MonadicFn, Op, RegArg, StatFn, Target, Test,
};
pub use pending::{PartialLine, Pending};
pub use program_text::{ProgramTextError, ProgramTextErrorKind};
pub use stack::{ImaginaryStack, StackRegister};

use std::sync::atomic::{AtomicU32, Ordering};

use display::DisplayFormat;
use entry::Entry;
use exec::Execution;
use flags::Flags;
use keyboard::{Held, Overlay};
use math::prob::Rng;
use matrix::Matrices;
use memory::Memory;
use parser::Parser;
#[cfg(feature = "serde")]
use persist::CalculatorRepr;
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
    display_format: DisplayFormat,
    radix_mark: RadixMark,
    angle: AngleMode,
    error: Option<Error>,
    rng: Rng,
    program: Program,
    program_mode: bool,
    overlay: Overlay,
    execution: Execution,
    /// The key held down by [`Calculator::hold`]. It is transient and not saved.
    #[cfg_attr(feature = "serde", serde(skip))]
    held: Option<Held>,
    #[cfg_attr(feature = "serde", serde(skip))]
    internal_errors: InternalErrors,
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
        // must be an atomic read-modify-write. `fetch_update` would be shorter, but it is
        // now deprecated for `try_update`, which arrived in Rust 1.95, after our minimum
        // version, 1.88.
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

// Fails to compile if `Calculator` stops being `Send` or `Sync`, which front ends rely on
// to share it or move it across threads. Rust derives both from the fields, so a `Cell` or
// `Rc` added anywhere inside would drop them silently; `InternalErrors` is atomic for this
// reason. The closure is only type-checked, never run.
const _: fn() = || {
    fn check<T: Send + Sync>() {}
    check::<Calculator>();
};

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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;
    use crate::exec::Run;
    use crate::invariant::Invariant;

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
                Pending::Sto {
                    arith: None,
                    dot: false,
                },
            ),
            (
                "STO .",
                Pending::Sto {
                    arith: None,
                    dot: true,
                },
            ),
            (
                "STO +",
                Pending::Sto {
                    arith: add,
                    dot: false,
                },
            ),
            (
                "STO + .",
                Pending::Sto {
                    arith: add,
                    dot: true,
                },
            ),
            (
                "STO -",
                Pending::Sto {
                    arith: Some(ArithOp::Sub),
                    dot: false,
                },
            ),
            (
                "STO *",
                Pending::Sto {
                    arith: Some(ArithOp::Mul),
                    dot: false,
                },
            ),
            (
                "STO /",
                Pending::Sto {
                    arith: Some(ArithOp::Div),
                    dot: false,
                },
            ),
            (
                "RCL",
                Pending::Rcl {
                    arith: None,
                    dot: false,
                },
            ),
            (
                "RCL .",
                Pending::Rcl {
                    arith: None,
                    dot: true,
                },
            ),
            (
                "RCL + .",
                Pending::Rcl {
                    arith: add,
                    dot: true,
                },
            ),
            ("STO g", Pending::StoRowCol),
            ("RCL g", Pending::RclRowCol),
            ("STO CHS", Pending::StoMatrix),
            ("RCL CHS", Pending::RclMatrix),
            ("f SIN", Pending::Dim),
            // Checks 41 and 65: the key after the f of GTO is handled as if it followed an f.
            ("GTO f SIN", Pending::Dim),
            ("GTO f CHS", Pending::Matrix),
            ("RCL SIN", Pending::RclDim),
            ("f CHS", Pending::Matrix),
            ("f EEX", Pending::SetResult),
            ("f GTO", Pending::Hyp),
            ("g GTO", Pending::HypInverse),
            ("f 7", Pending::Format(FormatKind::Fix)),
            ("f 8", Pending::Format(FormatKind::Sci)),
            ("f 9", Pending::Format(FormatKind::Eng)),
            ("GTO", Pending::Gto { dot: false }),
            ("GTO .", Pending::Gto { dot: true }),
            ("GSB", Pending::Gsb { dot: false }),
            ("GSB .", Pending::Gsb { dot: true }),
            ("GTO CHS", Pending::GtoLine(PartialLine::new(&[]).unwrap())),
            (
                "GTO CHS 1",
                Pending::GtoLine(PartialLine::new(&[Digit::D1]).unwrap()),
            ),
            (
                "GTO CHS 1 2",
                Pending::GtoLine(PartialLine::new(&[Digit::D1, Digit::D2]).unwrap()),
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
            ("g 6", Pending::TestFlag),
            ("f 4", Pending::Exchange { dot: false }),
            ("f 4 .", Pending::Exchange { dot: true }),
            ("f 5", Pending::Dse { dot: false }),
            ("f 5 .", Pending::Dse { dot: true }),
            ("f 6", Pending::Isg { dot: false }),
            ("f 6 .", Pending::Isg { dot: true }),
            // The f after an instruction is not part of it.
            (
                "STO f",
                Pending::Sto {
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
            .set(Reg::numbered(Digit::D1), Real::from_scaled(602, -5))
            .unwrap();
        let skips: Vec<bool> = (0..4)
            .map(|_| c.loop_step(slot(1), true).unwrap())
            .collect();
        assert_eq!(skips, [false, false, false, true]);
        // DSE: 6.00002 -> 4 -> 2 -> 0 skips (0 <= 0).
        c.memory
            .set(Reg::numbered(Digit::D1), Real::from_scaled(600_002, -5))
            .unwrap();
        let skips: Vec<bool> = (0..3)
            .map(|_| c.loop_step(slot(1), false).unwrap())
            .collect();
        assert_eq!(skips, [false, false, true]);
        // Digits beyond yy do not change the limit (10) or the step (2).
        c.memory
            .set(Reg::numbered(Digit::D1), Real::from_scaled(10_021, -6))
            .unwrap();
        assert_eq!(c.loop_step(slot(1), true), Ok(false));
        assert_eq!(
            c.memory.get(Reg::numbered(Digit::D1)),
            Ok(Real::from_scaled(2_010_021, -6))
        );
        // A missing register fails and changes nothing.
        c.memory.resize(1).unwrap();
        assert_eq!(c.loop_step(slot(5), true), Err(Error::ImproperRegister));
    }

    #[test]
    fn flag_test_reports_flag() {
        let mut c = Calculator::new();
        assert_eq!(c.flag_is_set(FlagArg::Number(Digit::D3)), Ok(false));
        c.flags.put(Digit::D3, true);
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
        let format = |v: &mut serde_json::Value, n: serde_json::Value| v["display_format"] = n;
        assert!(load(&|v| format(v, serde_json::json!({"kind": "Fix", "count": 4}))).is_ok());
        assert!(load(&|v| format(v, serde_json::json!({"kind": "Fix", "count": -6}))).is_ok());
        let err =
            load(&|v| format(v, serde_json::json!({"kind": "Fix", "count": 200}))).unwrap_err();
        assert!(err.to_string().contains("200"), "{err}");
        assert!(load(&|v| format(v, serde_json::json!({"kind": "Sci", "count": 10}))).is_err());
        assert!(load(&|v| format(v, serde_json::json!({"kind": "Eng", "count": -7}))).is_err());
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
        assert!(c.execution.integrator.is_some());
        assert_eq!(c.pool().free(), Some(0));
        c
    }

    #[test]
    fn recording_a_line_frees_the_registers_of_a_halted_integral() {
        let mut c = full_pool_with_halted_integral();
        // The eighth byte needs a second program register.
        c.press_keys("g R/S ENTER").unwrap();
        assert_eq!(c.error, None);
        assert!(c.execution.integrator.is_none());
        assert_eq!(c.program_lines().len(), 8);
        assert_eq!(c.pool().free(), Some(22));
    }

    #[test]
    fn loading_a_program_frees_the_registers_of_a_halted_integral() {
        let mut c = full_pool_with_halted_integral();
        // 24 registers are free without the ∫ and the old program, so 168 bytes fit.
        assert_eq!(c.load_program(&"36\n".repeat(168)), Ok(()));
        assert!(c.execution.integrator.is_none());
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
    pub(crate) struct Xorshift(pub(crate) u64);

    impl Xorshift {
        pub(crate) fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        /// A number below `n`.
        pub(crate) fn below(&mut self, n: usize) -> usize {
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
                notation: c.notation(),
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
                let checked = c.execution.run == Run::Stopped && c.error.is_none();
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
