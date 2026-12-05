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
//! storage registers, FIX/SCI/ENG display, the DEG/RAD/GRAD mode setting, and the
//! scientific, conversion, probability and statistics functions. The functions
//! themselves live in [`math`] and do not depend on [`Calculator`].

pub mod display;
pub mod entry;
pub mod error;
pub mod flags;
pub mod keys;
pub mod listing;
pub mod math;
pub mod memory;
pub mod number;
pub mod op;
pub mod parser;
pub mod stack;

pub use display::{Annunciators, Display, Notation};
pub use error::Error;
pub use keys::{Key, ParseKeyError};
pub use listing::Listing;
pub use memory::Reg;
pub use number::Real;
pub use op::{
    AngleMode, ArithOp, DyadicFn, FlagArg, FormatKind, Label, LiftEffect, MonadicFn, Op, RegArg,
    StatFn, Target, Test,
};

use entry::Entry;
use flags::Flags;
use math::prob::Rng;
use math::stats::Sums;
use memory::Memory;
use number::Arith;
use parser::{Parser, Prefix};
use stack::Stack;

/// The register named by `arg`. Indirect addressing through I is not executed yet.
fn direct(arg: RegArg) -> Result<Reg, Error> {
    match arg {
        RegArg::Direct(reg) => Ok(reg),
        RegArg::Indirect => Err(Error::ImproperRegister),
    }
}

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
    rng: Rng,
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
                f: prefix == Prefix::F || self.parser.awaiting_gold_argument(),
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

    /// Runs one op and then sets the stack-lift flag as [`Op::lift_effect`] says.
    ///
    /// While a number is still being keyed in after the op, the flag is left as it is.
    /// On error, only the entry state and flag 9 (if the ended entry overflowed) have
    /// changed.
    fn execute(&mut self, op: Op) -> Result<(), Error> {
        let lift_before = self.stack.lift_enabled();
        if op.terminates_entry()
            && let Some(entry) = self.entry.take()
            && entry.value_checked().overflow
        {
            self.flags.set_overflow(true);
        }
        self.apply(op)?;
        if self.entry.is_none() {
            let lift = match op.lift_effect() {
                LiftEffect::Enable => true,
                LiftEffect::Disable => false,
                LiftEffect::Neutral => lift_before,
            };
            self.stack.set_lift(lift);
        }
        Ok(())
    }

    /// Performs the effect of an op on the stack, registers, flags and settings.
    ///
    /// Apart from [`Stack::push`] enabling stack lift when it puts a number in X, it leaves
    /// the lift flag to [`Calculator::execute`], which sets it from [`Op::lift_effect`].
    fn apply(&mut self, op: Op) -> Result<(), Error> {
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
            Op::Sto(reg) => self.memory.set(direct(reg)?, self.stack.x())?,
            Op::StoArith(a, reg) => {
                let reg = direct(reg)?;
                let result = self.arith(a, self.memory.get(reg)?, self.stack.x())?;
                self.memory.set(reg, result)?;
            }
            Op::Rcl(reg) => {
                let reg = direct(reg)?;
                let value = self.memory.get(reg)?;
                self.stack.push(value);
            }
            Op::RclArith(a, reg) => {
                let reg = direct(reg)?;
                let result = self.arith(a, self.stack.x(), self.memory.get(reg)?)?;
                self.stack.unary_result(result);
            }
            Op::Label(_)
            | Op::Gto(_)
            | Op::Gsb(_)
            | Op::Rtn
            | Op::RunStop
            | Op::Pause
            | Op::Test(_)
            | Op::SetFlag(_)
            | Op::ClearFlag(_)
            | Op::TestFlag(_)
            | Op::Exchange(_)
            | Op::Dse(_)
            | Op::Isg(_)
            | Op::DimRegisters
            | Op::RclDim
            | Op::IndirectFormat(_)
            | Op::GotoLine(_)
            | Op::ProgramMode
            | Op::SingleStep
            | Op::BackStep
            | Op::MemoryStatus
            | Op::ClearProgram
            | Op::UserMode => {}
            Op::ClearReg => {
                self.memory.clear();
            }
            Op::Fix(n) => self.notation = Notation::Fix(n),
            Op::Sci(n) => self.notation = Notation::Sci(n),
            Op::Eng(n) => self.notation = Notation::Eng(n),
            Op::SetAngle(mode) => self.angle = mode,
            Op::Monadic(f) => {
                let result = math::monadic(f, self.stack.x(), self.angle, self.notation)?;
                let value = self.checked(result);
                self.stack.unary_result(value);
            }
            Op::Dyadic(f) => {
                let result = math::dyadic(f, self.stack.y(), self.stack.x())?;
                let value = self.checked(result);
                self.stack.binary_result(value);
            }
            Op::Percent => {
                let result = math::sci::percent(self.stack.y(), self.stack.x());
                let value = self.checked(result);
                self.stack.unary_result(value);
            }
            Op::DeltaPercent => {
                let result = math::sci::percent_change(self.stack.y(), self.stack.x())?;
                let value = self.checked(result);
                self.stack.unary_result(value);
            }
            Op::ToPolar => {
                let (x, y) = (self.stack.x(), self.stack.y());
                let (r, theta) = math::conv::to_polar(x, y, self.angle)?;
                let (r, theta) = (self.checked(r), self.checked(theta));
                self.stack.pair_result(r, theta);
            }
            Op::ToRect => {
                let (r, theta) = (self.stack.x(), self.stack.y());
                let (x, y) = math::conv::to_rect(r, theta, self.angle)?;
                let (x, y) = (self.checked(x), self.checked(y));
                self.stack.pair_result(x, y);
            }
            Op::Pi => self.stack.push(math::sci::pi()),
            Op::Random => {
                let value = self.rng.next_value();
                self.stack.push(value);
            }
            Op::StoRandom => self.rng.reseed(self.stack.x()),
            Op::RclRandom => self.stack.push(self.rng.current()),
            Op::Stat(s) => self.statistics(s)?,
        }
        Ok(())
    }

    /// Runs a statistics operation on R2 to R7. On error nothing has changed.
    fn statistics(&mut self, op: StatFn) -> Result<(), Error> {
        let sums = Sums::from_array(self.memory.statistics());
        let (x, y) = (self.stack.x(), self.stack.y());
        match op {
            StatFn::Add | StatFn::Remove => {
                let out = if op == StatFn::Add {
                    sums.add(x, y)
                } else {
                    sums.remove(x, y)
                };
                self.flags
                    .set_overflow(self.flags.overflow() || out.overflow);
                self.memory.set_statistics(out.value.to_array());
                self.stack.sigma_result(out.value.n);
            }
            StatFn::Clear => {
                self.memory.set_statistics([Real::ZERO; memory::STAT_COUNT]);
                self.stack.clear_stack();
            }
            StatFn::Mean | StatFn::StdDev | StatFn::LinearRegression => {
                let out = match op {
                    StatFn::Mean => sums.mean()?,
                    StatFn::StdDev => sums.std_dev()?,
                    _ => sums.regression()?,
                };
                self.flags
                    .set_overflow(self.flags.overflow() || out.overflow);
                // The first value of the pair ends in X, the second in Y.
                let (first, second) = out.value;
                self.stack.push(second);
                self.stack.push(first);
            }
            StatFn::Estimate => {
                let out = sums.estimate(x)?;
                self.flags
                    .set_overflow(self.flags.overflow() || out.overflow);
                let (yhat, r) = out.value;
                self.stack.estimate_result(yhat, r);
            }
        }
        Ok(())
    }

    /// Returns the value of `result`, setting flag 9 if it overflowed.
    fn checked(&mut self, result: Arith) -> Real {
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
        if result.overflow {
            self.flags.set_overflow(true);
        }
        Ok(result.value)
    }
}
