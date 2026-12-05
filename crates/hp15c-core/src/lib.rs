//! Core library of an HP-15C calculator emulator.
//!
//! The emulator reimplements the calculator's behavior directly (no ROM or CPU
//! emulation), following the *HP-15C Owner's Handbook*. Input flows through three stages:
//!
//! 1. A physical [`Key`] is pressed.
//! 2. The [`parser::Parser`] tracks the `f`/`g` prefixes and pending arguments and emits
//!    a complete [`Op`].
//! 3. [`Calculator`] executes the `Op` on its stack, registers and flags.
//!
//! It supports number entry, the stack, the four arithmetic operations,
//! storage registers, FIX/SCI/ENG display and the DEG/RAD/GRAD mode setting.

pub mod display;
pub mod entry;
pub mod error;
pub mod flags;
pub mod keys;
pub mod memory;
pub mod number;
pub mod op;
pub mod parser;
pub mod stack;

pub use display::{Annunciators, Display, Notation};
pub use error::Error;
pub use keys::{Key, ParseKeyError};
pub use memory::Reg;
pub use number::Real;
pub use op::{AngleMode, ArithOp, Op};

use entry::Entry;
use flags::Flags;
use memory::Memory;
use parser::{Parser, Prefix};
use stack::Stack;

/// An HP-15C calculator.
///
/// Press keys with [`Calculator::press`] or [`Calculator::press_keys`] and read the
/// result from [`Calculator::display`].
///
/// With the `serde` feature, `Calculator` implements `Serialize` and `Deserialize`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// // (9 - 4) × 6
/// calc.press_keys("9 ENTER 4 - 6 *").unwrap();
/// assert_eq!(calc.display().text, "30.0000");
///
/// // FIX 2, then 1 ÷ 3.
/// calc.press_keys("f 7 2 1 ENTER 3 /").unwrap();
/// assert_eq!(calc.display().text, "0.33");
///
/// // Division by zero shows Error 0; the next key only clears it.
/// calc.press_keys("0 /").unwrap();
/// assert_eq!(calc.display().text, "Error 0");
/// calc.press_keys("ENTER").unwrap();
/// assert_eq!(calc.display().text, "0.00");
/// ```
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Calculator {
    stack: Stack,
    memory: Memory,
    flags: Flags,
    parser: Parser,
    entry: Option<Entry>,
    notation: Notation,
    angle: AngleMode,
    error: Option<Error>,
}

impl Calculator {
    /// A calculator in its initial state: stack and registers zero, `FIX 4`, `DEG`.
    pub fn new() -> Self {
        Calculator::default()
    }

    /// Presses a key.
    ///
    /// The overflow flag (flag 9) stays set, and the display keeps blinking, until `←`
    /// or ON is pressed. `←` then does nothing else (X and stack lift are unchanged),
    /// unless a prefix or argument is pending. Other keys execute normally.
    ///
    /// While an error is displayed, the next key only clears the error and is not
    /// executed. Errors in the executed operation show as `Error N` and leave the stack
    /// and registers unchanged.
    pub fn press(&mut self, key: Key) {
        if key == Key::On {
            self.flags.set_overflow(false);
        }
        if self.error.take().is_some() {
            self.parser.reset();
            return;
        }
        if key == Key::Backspace && self.flags.overflow() && self.parser.is_idle() {
            self.flags.set_overflow(false);
            return;
        }
        if let Some(op) = self.parser.feed(key)
            && let Err(e) = self.execute(op)
        {
            self.error = Some(e);
        }
    }

    /// Presses a whitespace-separated sequence of keys given by mnemonic, for example
    /// `"f 7 2"` (FIX 2) or `"STO + 3"`. See [`Key::mnemonic`] for the names.
    ///
    /// # Errors
    ///
    /// Returns [`ParseKeyError`] if a word is not a key mnemonic. No key is pressed in
    /// that case.
    pub fn press_keys(&mut self, keys: &str) -> Result<(), ParseKeyError> {
        let sequence = keys::parse_sequence(keys)?;
        for key in sequence {
            self.press(key);
        }
        Ok(())
    }

    /// The current display.
    pub fn display(&self) -> Display {
        let text = if let Some(e) = self.error {
            format!("Error {}", e.number())
        } else if let Some(entry) = &self.entry {
            entry.text()
        } else {
            display::format_real(self.stack.x(), self.notation)
        };
        let prefix = self.parser.prefix();
        Display {
            text,
            blinking: self.flags.overflow(),
            annunciators: Annunciators {
                f: prefix == Prefix::F,
                g: prefix == Prefix::G,
                rad: self.angle == AngleMode::Rad,
                grad: self.angle == AngleMode::Grad,
                ..Annunciators::default()
            },
        }
    }

    /// All 10 digits of X, for example `6666666667`. Holding f CLEAR PREFIX shows this
    /// on the real calculator.
    pub fn mantissa_digits(&self) -> String {
        self.stack.x().digits()
    }

    /// Register X.
    pub fn x(&self) -> Real {
        self.stack.x()
    }

    /// Register Y.
    pub fn y(&self) -> Real {
        self.stack.y()
    }

    /// Register Z.
    pub fn z(&self) -> Real {
        self.stack.z()
    }

    /// Register T.
    pub fn t(&self) -> Real {
        self.stack.t()
    }

    /// The LASTx register.
    pub fn last_x(&self) -> Real {
        self.stack.last_x()
    }

    /// The contents of a storage register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register does not exist.
    pub fn register(&self, reg: Reg) -> Result<Real, Error> {
        self.memory.get(reg)
    }

    /// The index register I.
    pub fn index_register(&self) -> Real {
        self.memory.index_register()
    }

    /// The current angle mode.
    pub fn angle_mode(&self) -> AngleMode {
        self.angle
    }

    /// The current number format.
    pub fn notation(&self) -> Notation {
        self.notation
    }

    /// Runs one op. On error, only the entry state and flag 9 (if the ended entry overflowed) have changed.
    fn execute(&mut self, op: Op) -> Result<(), Error> {
        if op.terminates_entry()
            && let Some(entry) = self.entry.take()
            && entry.value_checked().overflow
        {
            self.flags.set_overflow(true);
        }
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
                None => {
                    self.stack.set_x(self.stack.x().negated());
                    self.stack.enable_lift();
                }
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
            Op::ClearPrefix => {}
            Op::Enter => self.stack.enter(),
            Op::Arith(a) => {
                let result = self.arith(a, self.stack.y(), self.stack.x())?;
                self.stack.binary_result(result);
            }
            Op::SwapXY => self.stack.swap_xy(),
            Op::RollDown => self.stack.roll_down(),
            Op::RollUp => self.stack.roll_up(),
            Op::ClearX => self.stack.clear_x(),
            Op::LastX => self.stack.recall_last_x(),
            Op::Sto(reg) => self.memory.set(reg, self.stack.x())?,
            Op::StoArith(a, reg) => {
                let result = self.arith(a, self.memory.get(reg)?, self.stack.x())?;
                self.memory.set(reg, result)?;
            }
            Op::Rcl(reg) => {
                let value = self.memory.get(reg)?;
                self.stack.push(value);
            }
            Op::RclArith(a, reg) => {
                let result = self.arith(a, self.stack.x(), self.memory.get(reg)?)?;
                self.stack.unary_result(result);
            }
            Op::ClearReg => {
                self.memory.clear();
                self.stack.enable_lift();
            }
            Op::Fix(n) => self.notation = Notation::Fix(n),
            Op::Sci(n) => self.notation = Notation::Sci(n),
            Op::Eng(n) => self.notation = Notation::Eng(n),
            Op::SetAngle(mode) => self.angle = mode,
        }
        Ok(())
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
        if result.overflow {
            self.flags.set_overflow(true);
        }
        Ok(result.value)
    }
}
