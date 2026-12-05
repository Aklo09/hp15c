//! The key parser: turns key presses into complete [`Op`]s.

use crate::keys::Key;
use crate::memory::Reg;
use crate::op::{AngleMode, ArithOp, DyadicFn, MonadicFn, Op, StatFn};

/// The shift state shown by the `f` and `g` annunciators.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Prefix {
    /// No prefix pending.
    #[default]
    None,
    /// The gold `f` key was pressed.
    F,
    /// The blue `g` key was pressed.
    G,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum NotationKind {
    Fix,
    Sci,
    Eng,
}

/// An instruction that still waits for its argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Pending {
    /// FIX, SCI or ENG waiting for the digit count.
    Notation(NotationKind),
    /// STO or RCL waiting for a register, after an optional operator and an optional `.`.
    Memory {
        recall: bool,
        arith: Option<ArithOp>,
        dot: bool,
        /// `f` was pressed; only `I` (the TAN key) is valid next, and RAN# (the ENTER
        /// key) for a plain STO or RCL.
        gold: bool,
    },
    /// HYP (`inverse` false) or HYP⁻¹ waiting for SIN, COS or TAN.
    Hyp { inverse: bool },
}

/// State machine that decodes key presses into [`Op`]s.
///
/// It tracks the `f`/`g` prefix and instructions with a pending argument, for example
/// `STO`, `+`, `.`, `3`. [`Parser::feed`] returns the op once the last key arrives.
/// A key that is not valid at the current point cancels the pending instruction and is
/// itself ignored. Keys that have no function here are ignored and clear any prefix.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Parser {
    prefix: Prefix,
    pending: Option<Pending>,
}

impl Parser {
    /// The prefix awaiting its function key.
    pub fn prefix(&self) -> Prefix {
        self.prefix
    }

    /// Whether no prefix or argument is pending.
    pub fn is_idle(&self) -> bool {
        self.prefix == Prefix::None && self.pending.is_none()
    }

    /// Whether STO or RCL was followed by `f` and now waits for I or RAN#.
    ///
    /// The calculator shows the `f` annunciator in this state.
    pub fn awaiting_gold_argument(&self) -> bool {
        matches!(self.pending, Some(Pending::Memory { gold: true, .. }))
    }

    /// Cancels any pending prefix and argument.
    pub fn reset(&mut self) {
        *self = Parser::default();
    }

    /// Processes one key press. Returns the completed op, if this key completes one.
    ///
    /// `ON` resets the parser. `f` and `g` set the prefix, replacing the other one.
    pub fn feed(&mut self, key: Key) -> Option<Op> {
        if key == Key::On {
            self.reset();
            return None;
        }
        if let Some(pending) = self.pending.take() {
            return self.feed_pending(pending, key);
        }
        let prefix = std::mem::take(&mut self.prefix);
        match key {
            Key::F => {
                self.prefix = Prefix::F;
                return None;
            }
            Key::G => {
                self.prefix = Prefix::G;
                return None;
            }
            _ => {}
        }
        match prefix {
            Prefix::None => self.unshifted(key),
            Prefix::F => self.gold(key),
            Prefix::G => self.blue(key),
        }
    }

    fn feed_pending(&mut self, pending: Pending, key: Key) -> Option<Op> {
        match pending {
            Pending::Notation(kind) => {
                let n = key.digit()?;
                Some(match kind {
                    NotationKind::Fix => Op::Fix(n),
                    NotationKind::Sci => Op::Sci(n),
                    NotationKind::Eng => Op::Eng(n),
                })
            }
            Pending::Hyp { inverse } => {
                let f = match (inverse, key) {
                    (false, Key::Sin) => MonadicFn::Sinh,
                    (false, Key::Cos) => MonadicFn::Cosh,
                    (false, Key::Tan) => MonadicFn::Tanh,
                    (true, Key::Sin) => MonadicFn::Asinh,
                    (true, Key::Cos) => MonadicFn::Acosh,
                    (true, Key::Tan) => MonadicFn::Atanh,
                    _ => return None,
                };
                Some(Op::Monadic(f))
            }
            Pending::Memory {
                recall,
                arith,
                dot,
                gold,
            } => {
                if key == Key::Enter && arith.is_none() && !dot {
                    return Some(if recall { Op::RclRandom } else { Op::StoRandom });
                }
                let reg = if gold {
                    (key == Key::Tan).then_some(Reg::I)
                } else if key == Key::Tan && !dot {
                    Some(Reg::I)
                } else {
                    None
                };
                if let Some(reg) = reg {
                    return Some(memory_op(recall, arith, reg));
                }
                if gold {
                    return None;
                }
                if let Some(n) = key.digit() {
                    let reg = if dot {
                        Reg::dotted(n)
                    } else {
                        Reg::numbered(n)
                    }?;
                    return Some(memory_op(recall, arith, reg));
                }
                match key {
                    Key::Dot if !dot => {
                        self.pending = Some(Pending::Memory {
                            recall,
                            arith,
                            dot: true,
                            gold: false,
                        });
                    }
                    Key::F if !dot => {
                        self.pending = Some(Pending::Memory {
                            recall,
                            arith,
                            dot,
                            gold: true,
                        });
                    }
                    Key::Add | Key::Subtract | Key::Multiply | Key::Divide
                        if arith.is_none() && !dot =>
                    {
                        self.pending = Some(Pending::Memory {
                            recall,
                            arith: arith_of(key),
                            dot,
                            gold: false,
                        });
                    }
                    _ => {}
                }
                None
            }
        }
    }

    fn unshifted(&mut self, key: Key) -> Option<Op> {
        if let Some(d) = key.digit() {
            return Some(Op::Digit(d));
        }
        match key {
            Key::Dot => Some(Op::DecimalPoint),
            Key::Eex => Some(Op::Eex),
            Key::Chs => Some(Op::Chs),
            Key::Enter => Some(Op::Enter),
            Key::Add | Key::Subtract | Key::Multiply | Key::Divide => arith_of(key).map(Op::Arith),
            Key::Sqrt => Some(Op::Monadic(MonadicFn::Sqrt)),
            Key::Ex => Some(Op::Monadic(MonadicFn::Exp)),
            Key::TenX => Some(Op::Monadic(MonadicFn::Exp10)),
            Key::Yx => Some(Op::Dyadic(DyadicFn::Power)),
            Key::Reciprocal => Some(Op::Monadic(MonadicFn::Reciprocal)),
            Key::Sin => Some(Op::Monadic(MonadicFn::Sin)),
            Key::Cos => Some(Op::Monadic(MonadicFn::Cos)),
            Key::Tan => Some(Op::Monadic(MonadicFn::Tan)),
            Key::SigmaPlus => Some(Op::Stat(StatFn::Add)),
            Key::SwapXY => Some(Op::SwapXY),
            Key::RollDown => Some(Op::RollDown),
            Key::Backspace => Some(Op::Backspace),
            Key::Sto | Key::Rcl => {
                self.pending = Some(Pending::Memory {
                    recall: key == Key::Rcl,
                    arith: None,
                    dot: false,
                    gold: false,
                });
                None
            }
            _ => None,
        }
    }

    fn gold(&mut self, key: Key) -> Option<Op> {
        match key {
            Key::D7 => self.pending = Some(Pending::Notation(NotationKind::Fix)),
            Key::D8 => self.pending = Some(Pending::Notation(NotationKind::Sci)),
            Key::D9 => self.pending = Some(Pending::Notation(NotationKind::Eng)),
            Key::Gto => self.pending = Some(Pending::Hyp { inverse: false }),
            Key::Backspace => return Some(Op::ClearPrefix),
            Key::SwapXY => return Some(Op::ClearReg),
            Key::D0 => return Some(Op::Monadic(MonadicFn::Factorial)),
            Key::D1 => return Some(Op::ToRect),
            Key::D2 => return Some(Op::Monadic(MonadicFn::ToHms)),
            Key::D3 => return Some(Op::Monadic(MonadicFn::ToRad)),
            Key::Add => return Some(Op::Dyadic(DyadicFn::Permutations)),
            Key::Enter => return Some(Op::Random),
            Key::Sto => return Some(Op::Monadic(MonadicFn::Frac)),
            Key::Gsb => return Some(Op::Stat(StatFn::Clear)),
            Key::SigmaPlus => return Some(Op::Stat(StatFn::LinearRegression)),
            Key::Dot => return Some(Op::Stat(StatFn::Estimate)),
            _ => {}
        }
        None
    }

    fn blue(&mut self, key: Key) -> Option<Op> {
        if key == Key::Gto {
            self.pending = Some(Pending::Hyp { inverse: true });
            return None;
        }
        blue(key)
    }
}

fn blue(key: Key) -> Option<Op> {
    match key {
        Key::Sqrt => Some(Op::Monadic(MonadicFn::Square)),
        Key::Ex => Some(Op::Monadic(MonadicFn::Ln)),
        Key::TenX => Some(Op::Monadic(MonadicFn::Log10)),
        Key::Yx => Some(Op::Percent),
        Key::Reciprocal => Some(Op::DeltaPercent),
        Key::Chs => Some(Op::Monadic(MonadicFn::Abs)),
        Key::Sto => Some(Op::Monadic(MonadicFn::Int)),
        Key::SwapXY => Some(Op::Monadic(MonadicFn::Round)),
        Key::Sin => Some(Op::Monadic(MonadicFn::Asin)),
        Key::Cos => Some(Op::Monadic(MonadicFn::Acos)),
        Key::Tan => Some(Op::Monadic(MonadicFn::Atan)),
        Key::Eex => Some(Op::Pi),
        Key::D0 => Some(Op::Stat(StatFn::Mean)),
        Key::Dot => Some(Op::Stat(StatFn::StdDev)),
        Key::SigmaPlus => Some(Op::Stat(StatFn::Remove)),
        Key::D1 => Some(Op::ToPolar),
        Key::D2 => Some(Op::Monadic(MonadicFn::ToHours)),
        Key::D3 => Some(Op::Monadic(MonadicFn::ToDeg)),
        Key::Add => Some(Op::Dyadic(DyadicFn::Combinations)),
        Key::D7 => Some(Op::SetAngle(AngleMode::Deg)),
        Key::D8 => Some(Op::SetAngle(AngleMode::Rad)),
        Key::D9 => Some(Op::SetAngle(AngleMode::Grad)),
        Key::RollDown => Some(Op::RollUp),
        Key::Backspace => Some(Op::ClearX),
        Key::Enter => Some(Op::LastX),
        _ => None,
    }
}

fn memory_op(recall: bool, arith: Option<ArithOp>, reg: Reg) -> Op {
    match (recall, arith) {
        (false, None) => Op::Sto(reg),
        (false, Some(a)) => Op::StoArith(a, reg),
        (true, None) => Op::Rcl(reg),
        (true, Some(a)) => Op::RclArith(a, reg),
    }
}

fn arith_of(key: Key) -> Option<ArithOp> {
    match key {
        Key::Add => Some(ArithOp::Add),
        Key::Subtract => Some(ArithOp::Sub),
        Key::Multiply => Some(ArithOp::Mul),
        Key::Divide => Some(ArithOp::Div),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &[Key]) -> Vec<Op> {
        let mut p = Parser::default();
        keys.iter().filter_map(|&k| p.feed(k)).collect()
    }

    #[test]
    fn sto_arith_dot_register() {
        let reg = Reg::dotted(3).unwrap();
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::Dot, Key::D3]),
            vec![Op::StoArith(ArithOp::Add, reg)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::D2]),
            vec![Op::Rcl(Reg::numbered(2).unwrap())]
        );
    }

    #[test]
    fn prefixes_switch_and_cancel() {
        assert_eq!(run(&[Key::F, Key::G, Key::Enter]), vec![Op::LastX]);
        assert_eq!(run(&[Key::G, Key::F, Key::D7, Key::D2]), vec![Op::Fix(2)]);
        // An unknown shifted key is ignored and clears the prefix.
        assert_eq!(run(&[Key::F, Key::Sqrt, Key::Enter]), vec![Op::Enter]);
        // An invalid argument cancels the pending STO and is not executed.
        assert_eq!(
            run(&[Key::Sto, Key::F, Key::D1, Key::D2]),
            vec![Op::Digit(2)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::D1, Key::D2]),
            vec![Op::Sto(Reg::numbered(1).unwrap()), Op::Digit(2)]
        );
        assert_eq!(run(&[Key::Sto, Key::Tan]), vec![Op::Sto(Reg::I)]);
        assert_eq!(run(&[Key::Rcl, Key::F, Key::Tan]), vec![Op::Rcl(Reg::I)]);
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::Tan]),
            vec![Op::StoArith(ArithOp::Add, Reg::I)]
        );
        assert_eq!(run(&[Key::F, Key::Backspace]), vec![Op::ClearPrefix]);
    }

    #[test]
    fn hyp_waits_for_trig_key() {
        assert_eq!(
            run(&[Key::F, Key::Gto, Key::Cos]),
            vec![Op::Monadic(MonadicFn::Cosh)]
        );
        assert_eq!(
            run(&[Key::G, Key::Gto, Key::Tan]),
            vec![Op::Monadic(MonadicFn::Atanh)]
        );
        // Any other key cancels HYP and is ignored.
        assert_eq!(
            run(&[Key::F, Key::Gto, Key::D5, Key::D6]),
            vec![Op::Digit(6)]
        );
        assert_eq!(
            run(&[Key::G, Key::Gto, Key::Sqrt, Key::Sin]),
            vec![Op::Monadic(MonadicFn::Sin)]
        );
    }

    #[test]
    fn random_number_register_keys() {
        assert_eq!(run(&[Key::Sto, Key::Enter]), vec![Op::StoRandom]);
        assert_eq!(run(&[Key::Sto, Key::F, Key::Enter]), vec![Op::StoRandom]);
        assert_eq!(run(&[Key::Rcl, Key::Enter]), vec![Op::RclRandom]);
        assert_eq!(run(&[Key::Rcl, Key::F, Key::Enter]), vec![Op::RclRandom]);
        assert_eq!(run(&[Key::F, Key::Enter]), vec![Op::Random]);
        // RAN# takes no operator or dot: the key cancels the STO and is ignored.
        assert_eq!(run(&[Key::Sto, Key::Add, Key::Enter]), vec![]);
        assert_eq!(run(&[Key::Sto, Key::Dot, Key::Enter]), vec![]);
        let mut p = Parser::default();
        p.feed(Key::Sto);
        assert!(!p.awaiting_gold_argument());
        p.feed(Key::F);
        assert!(p.awaiting_gold_argument());
    }

    #[test]
    fn on_clears_pending() {
        assert_eq!(run(&[Key::Sto, Key::On, Key::D1]), vec![Op::Digit(1)]);
        assert_eq!(run(&[Key::F, Key::On, Key::D1]), vec![Op::Digit(1)]);
    }
}
