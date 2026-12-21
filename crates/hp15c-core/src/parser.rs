//! The key parser: turns key presses into complete [`Op`]s.

use crate::digit::Digit;
use crate::invariant::Invariant;
use crate::keys::Key;
use crate::matrix::MatrixName;
use crate::memory::Reg;
use crate::op::{
    AngleMode, ArithOp, DimArg, DyadicFn, ElementArg, FlagArg, FormatArg, FormatKind, Label,
    LineNumber, MatrixFn, MonadicFn, Op, RegArg, StatFn, Target, Test,
};
use crate::pending::{PartialLine, Pending as PublicPending};

/// The shift state shown by the `f` and `g` annunciators.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) enum Prefix {
    /// No prefix pending.
    #[default]
    None,
    /// The gold `f` key was pressed.
    F,
    /// The blue `g` key was pressed.
    G,
}

/// The instruction a pending flag argument belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum FlagKind {
    Set,
    Clear,
    Test,
}

/// The instruction a pending register argument belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum RegisterKind {
    Exchange,
    Dse,
    Isg,
}

/// The digits of a GTO CHS line number typed so far: at most two, and `value` fits in
/// `digits` digits (0 when there are none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "LineStateRepr"))]
struct LineState {
    digits: u8,
    value: u16,
}

/// The shape of [`LineState`] before its range is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct LineStateRepr {
    digits: u8,
    value: u16,
}

#[cfg(feature = "serde")]
impl TryFrom<LineStateRepr> for LineState {
    type Error = String;

    fn try_from(v: LineStateRepr) -> Result<Self, String> {
        if v.digits <= 2 && v.value < 10u16.pow(u32::from(v.digits)) {
            Ok(LineState {
                digits: v.digits,
                value: v.value,
            })
        } else {
            Err(format!(
                "invalid line number state: {} digits, value {}",
                v.digits, v.value
            ))
        }
    }
}

/// An instruction that still waits for its argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
enum Pending {
    /// FIX, SCI or ENG waiting for the digit count or I.
    Notation(FormatKind),
    /// STO or RCL waiting for a register, after an optional operator and an optional `.`.
    Memory {
        recall: bool,
        arith: Option<ArithOp>,
        dot: bool,
    },
    /// STO g (`recall` false) or RCL g waiting for `(i)` or a matrix letter A to E.
    RowCol { recall: bool },
    /// RCL DIM waiting for `(i)`, I or a matrix letter A to E.
    RclDim,
    /// DIM waiting for `(i)`, I or a matrix letter A to E.
    Dim,
    /// STO MATRIX (`recall` false) or RCL MATRIX waiting for a matrix letter A to E.
    MatrixOf { recall: bool },
    /// MATRIX waiting for its digit, 0 to 9.
    MatrixFn,
    /// RESULT waiting for a matrix letter A to E.
    Result,
    /// HYP (`inverse` false) or HYP⁻¹ waiting for SIN, COS or TAN.
    Hyp { inverse: bool },
    /// GTO (`gsb` false) or GSB waiting for a label, after an optional `.`.
    Target { gsb: bool, dot: bool },
    /// GTO CHS waiting for the remaining digits of the line number.
    Line(LineState),
    /// LBL waiting for a label, after an optional `.`.
    Label { dot: bool },
    /// SOLVE waiting for a label A to E, 0 to 9 or `.n`; I is not accepted.
    Solve { dot: bool },
    /// ∫ waiting for a label A to E, 0 to 9 or `.n`; I is not accepted.
    Integrate { dot: bool },
    /// TEST waiting for its digit.
    Test,
    /// SF, CF or F? waiting for a flag number or I.
    Flag(FlagKind),
    /// x⇄, DSE or ISG waiting for a register, after an optional `.`.
    Register { kind: RegisterKind, dot: bool },
}

impl Pending {
    /// Returns `true` if an `f` key may come before the argument without changing it.
    fn accepts_gold(self) -> bool {
        match self {
            Pending::Hyp { .. } | Pending::Line(_) | Pending::MatrixFn | Pending::RowCol { .. } => {
                false
            }
            Pending::Memory { dot, .. }
            | Pending::Target { dot, .. }
            | Pending::Label { dot }
            | Pending::Solve { dot }
            | Pending::Integrate { dot }
            | Pending::Register { dot, .. } => !dot,
            _ => true,
        }
    }
}

/// Returns `true` if `key` is an argument key whose meaning is a gold function.
///
/// These are I, (i), DIM, the labels A to E, and RAN#. Only these may follow the `f` of
/// an abbreviated sequence; MATRIX and RESULT (CHS and EEX) may too, but only after a
/// plain STO or RCL (see [`follows_gold`]).
fn is_gold_function(key: Key) -> bool {
    matches!(
        key,
        Key::Tan
            | Key::Cos
            | Key::Sin
            | Key::Enter
            | Key::Sqrt
            | Key::Ex
            | Key::TenX
            | Key::Yx
            | Key::Reciprocal
    )
}

/// Returns `true` if `key` may follow the `f` that came after `pending`'s keys.
fn follows_gold(pending: Pending, key: Key) -> bool {
    is_gold_function(key)
        || (matches!(key, Key::Chs | Key::Eex)
            && matches!(
                pending,
                Pending::Memory {
                    arith: None,
                    dot: false,
                    ..
                }
            ))
}

/// State machine that decodes key presses into [`Op`]s.
///
/// It tracks the `f`/`g` prefix and instructions with a pending argument, for example
/// `STO`, `+`, `.`, `3`. [`Parser::feed`] returns the op once the last key arrives.
/// A key that is not valid at the current point cancels the pending instruction and is
/// then handled as a fresh key: executed in Run mode, recorded in P/R mode (`RCL . SIN`
/// is SIN, measured on an original HP-15C, 2026-12-09). `←` only cancels. Keys that have
/// no function here are ignored and clear any prefix.
///
/// An instruction waiting for an argument accepts an `f` before a key that is a gold
/// function (`STO f TAN` for `STO I`, `STO f √x` for `STO A`). CHS (MATRIX) and EEX
/// (RESULT) are accepted after that `f` only for a plain STO or RCL (`RCL f CHS` for
/// `RCL MATRIX`). A key that does not fit after that `f` cancels the instruction and is
/// handled as if pressed right after the `f`, so the `f` counts: `GTO f SIN` starts DIM
/// and `GTO f CHS` starts MATRIX (see [`Parser::feed_checked`]).
///
/// STO, RCL, `x⇄`, DSE and ISG take a matrix letter A to E as a register: the element at
/// row R0 and column R1. A plain STO or RCL followed by `g` and then a letter or `(i)` is
/// the row-and-column form from the stack (`STO g A`). While USER mode is on, a plain STO
/// or RCL of a letter or `(i)` is the "User" form ([`Op::StoUser`], [`Op::RclUser`]).
///
/// `f ÷` is SOLVE and `f ×` is ∫; both wait for a label like GSB does (not I), in USER
/// mode too.
///
/// The five keys √x, eˣ, 10ˣ, yˣ and 1/x are also the labels A to E. Outside USER mode
/// `f` followed by one of them is `GSB A` to `GSB E` and the plain key is the function;
/// in USER mode the two swap. USER mode is part of the parser state because it decides
/// what these keys mean; [`Parser::reset`] keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Parser {
    prefix: Prefix,
    pending: Option<Pending>,
    /// `f` was pressed while `pending` waited for its argument.
    gold: bool,
    /// USER mode: the unshifted A to E keys call labels and `f` gives their functions.
    user: bool,
}

impl Parser {
    /// Returns the prefix awaiting its function key.
    pub fn prefix(&self) -> Prefix {
        self.prefix
    }

    /// Returns the instruction waiting for its argument, in its public form.
    pub fn pending(&self) -> Option<PublicPending> {
        Some(match self.pending? {
            Pending::Notation(kind) => PublicPending::Notation(kind),
            Pending::Memory {
                recall: false,
                arith,
                dot,
            } => PublicPending::Store { arith, dot },
            Pending::Memory {
                recall: true,
                arith,
                dot,
            } => PublicPending::Recall { arith, dot },
            Pending::RowCol { recall: false } => PublicPending::StoreRowCol,
            Pending::RowCol { recall: true } => PublicPending::RecallRowCol,
            Pending::RclDim => PublicPending::RecallDim,
            Pending::Dim => PublicPending::Dim,
            Pending::MatrixOf { recall: false } => PublicPending::StoreMatrix,
            Pending::MatrixOf { recall: true } => PublicPending::RecallMatrix,
            Pending::MatrixFn => PublicPending::Matrix,
            Pending::Result => PublicPending::Result,
            Pending::Hyp { inverse: false } => PublicPending::Hyp,
            Pending::Hyp { inverse: true } => PublicPending::HypInverse,
            Pending::Target { gsb: false, dot } => PublicPending::Goto { dot },
            Pending::Target { gsb: true, dot } => PublicPending::Gosub { dot },
            Pending::Line(line) => PublicPending::GotoLine(
                PartialLine::from_number(line.digits, line.value).or_invariant(PartialLine::EMPTY),
            ),
            Pending::Label { dot } => PublicPending::Label { dot },
            Pending::Solve { dot } => PublicPending::Solve { dot },
            Pending::Integrate { dot } => PublicPending::Integrate { dot },
            Pending::Test => PublicPending::Test,
            Pending::Flag(FlagKind::Set) => PublicPending::SetFlag,
            Pending::Flag(FlagKind::Clear) => PublicPending::ClearFlag,
            Pending::Flag(FlagKind::Test) => PublicPending::IsFlagSet,
            Pending::Register {
                kind: RegisterKind::Exchange,
                dot,
            } => PublicPending::Exchange { dot },
            Pending::Register {
                kind: RegisterKind::Dse,
                dot,
            } => PublicPending::Dse { dot },
            Pending::Register {
                kind: RegisterKind::Isg,
                dot,
            } => PublicPending::Isg { dot },
        })
    }

    /// Returns `true` if no prefix or argument is pending.
    pub fn is_idle(&self) -> bool {
        self.prefix == Prefix::None && self.pending.is_none()
    }

    /// Returns `true` if `f` was pressed while an instruction waited for its argument.
    ///
    /// The calculator shows the `f` annunciator in this state.
    pub fn awaiting_gold_argument(&self) -> bool {
        self.gold
    }

    /// Returns `true` if USER mode is on.
    pub fn user_mode(&self) -> bool {
        self.user
    }

    /// Switches USER mode on or off.
    ///
    /// A pending prefix or argument is left alone.
    pub(crate) fn toggle_user(&mut self) {
        self.user = !self.user;
    }

    /// Cancels any pending prefix and argument.
    ///
    /// USER mode stays as it is.
    pub fn reset(&mut self) {
        *self = Parser {
            user: self.user,
            ..Parser::default()
        };
    }

    /// Processes one key press and returns the completed op, if this key completes one.
    ///
    /// `ON` resets the parser. `f` and `g` set the prefix, replacing the other one. A key
    /// that does not fit after a pending instruction cancels the instruction and is then
    /// handled as a fresh key, or as a key after `f` if the instruction had an `f` (see
    /// [`Parser::feed_checked`]).
    pub fn feed(&mut self, key: Key) -> Option<Op> {
        self.feed_checked(key).0
    }

    /// Processes one key press like [`Parser::feed`], and also says whether the key
    /// cancelled a pending instruction because it did not fit.
    ///
    /// A cancelled key still gives its own op, if it completes one, so a caller that
    /// needs exactly the keys of one instruction checks the flag.
    ///
    /// The cancelling key is then handled as if no instruction had been pending: `f` and
    /// `g` start their prefix, and any other key acts as itself (`GTO SIN` gives SIN). The
    /// exceptions are `ON`, which resets the parser, and `←`, which only cancels. After
    /// the `f` of a pending instruction the key is handled as if it followed that `f`
    /// (`GTO f SIN` starts DIM and `GTO f CHS` starts MATRIX; measured on an original
    /// HP-15C, 2026-12-12, checks 41 and 65 in `docs/checks-round3.md`, for GTO only).
    pub fn feed_checked(&mut self, key: Key) -> (Option<Op>, bool) {
        if key == Key::On {
            self.reset();
            return (None, false);
        }
        let Some(pending) = self.pending.take() else {
            return (self.feed_fresh(key), false);
        };
        let gold = std::mem::take(&mut self.gold);
        if key == Key::F && !gold && pending.accepts_gold() {
            self.pending = Some(pending);
            self.gold = true;
            return (None, false);
        }
        if !gold || follows_gold(pending, key) {
            let op = self.feed_pending(pending, key);
            if op.is_some() || self.pending.is_some() {
                return (op, false);
            }
        }
        if key == Key::Backspace {
            return (None, true);
        }
        // After the `f` of the instruction the key is handled as if pressed right after
        // that `f` (`GTO f SIN` is DIM, `GTO f CHS` is MATRIX; checks 41 and 65).
        if gold {
            self.prefix = Prefix::F;
        }
        (self.feed_fresh(key), true)
    }

    /// Handles `key` when no instruction waits for an argument: `f` and `g` set the
    /// prefix, any other key completes an op or starts a pending instruction.
    fn feed_fresh(&mut self, key: Key) -> Option<Op> {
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
                let arg = if key == Key::Tan {
                    FormatArg::Indirect
                } else {
                    FormatArg::Number(key.digit()?)
                };
                Some(Op::Format(kind, arg))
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
            Pending::Memory { recall, arith, dot } => {
                let plain = arith.is_none() && !dot;
                if key == Key::Enter && plain {
                    return Some(if recall { Op::RclRandom } else { Op::StoRandom });
                }
                if key == Key::Sin && recall && plain {
                    self.pending = Some(Pending::RclDim);
                    return None;
                }
                if key == Key::SigmaPlus && recall && plain {
                    return Some(Op::Stat(StatFn::Recall));
                }
                if key == Key::Chs && plain {
                    self.pending = Some(Pending::MatrixOf { recall });
                    return None;
                }
                if key == Key::G && plain {
                    self.pending = Some(Pending::RowCol { recall });
                    return None;
                }
                if key == Key::Eex && plain {
                    return Some(if recall { Op::RclResult } else { Op::StoResult });
                }
                let reg = match key {
                    Key::Tan if !dot => Some(RegArg::Direct(Reg::I)),
                    Key::Cos if !dot => Some(RegArg::Indirect),
                    _ if !dot && MatrixName::from_key(key).is_some() => {
                        MatrixName::from_key(key).map(RegArg::Matrix)
                    }
                    _ => key.digit().map(|n| digit_register(n, dot)),
                };
                if let Some(reg) = reg {
                    return Some(memory_op(recall, arith, reg, self.user));
                }
                match key {
                    Key::Dot if !dot => {
                        self.pending = Some(Pending::Memory {
                            recall,
                            arith,
                            dot: true,
                        });
                    }
                    Key::Add | Key::Subtract | Key::Multiply | Key::Divide if plain => {
                        self.pending = Some(Pending::Memory {
                            recall,
                            arith: ArithOp::from_key(key),
                            dot,
                        });
                    }
                    _ => {}
                }
                None
            }
            Pending::RowCol { recall } => {
                let arg = match key {
                    Key::Cos => ElementArg::Indirect,
                    _ => ElementArg::Matrix(MatrixName::from_key(key)?),
                };
                Some(if recall {
                    Op::RclRowCol(arg)
                } else {
                    Op::StoRowCol(arg)
                })
            }
            Pending::RclDim => dim_arg(key).map(Op::RclDim),
            Pending::Dim => dim_arg(key).map(Op::Dim),
            Pending::MatrixOf { recall } => MatrixName::from_key(key).map(|name| {
                if recall {
                    Op::RclMatrix(name)
                } else {
                    Op::StoMatrix(name)
                }
            }),
            Pending::MatrixFn => key.digit().map(|d| Op::Matrix(MatrixFn::from_digit(d))),
            Pending::Result => MatrixName::from_key(key).map(Op::SetResult),
            Pending::Target { gsb, dot } => {
                let make = |target| {
                    if gsb {
                        Op::Gsb(target)
                    } else {
                        Op::Gto(target)
                    }
                };
                if let Some(label) = label_of(key, dot) {
                    return Some(make(Target::Label(label)));
                }
                match key {
                    Key::Tan if !dot => Some(make(Target::Indirect)),
                    Key::Dot if !dot => {
                        self.pending = Some(Pending::Target { gsb, dot: true });
                        None
                    }
                    Key::Chs if !gsb && !dot => {
                        self.pending = Some(Pending::Line(LineState {
                            digits: 0,
                            value: 0,
                        }));
                        None
                    }
                    _ => None,
                }
            }
            Pending::Line(line) => {
                let value = line
                    .value
                    .checked_mul(10)?
                    .checked_add(u16::from(key.digit()?.get()))?;
                if line.digits >= 2 {
                    Some(Op::GotoLine(LineNumber::new(value)?))
                } else {
                    self.pending = Some(Pending::Line(LineState {
                        digits: line.digits + 1,
                        value,
                    }));
                    None
                }
            }
            Pending::Label { dot } => {
                if let Some(label) = label_of(key, dot) {
                    return Some(Op::Label(label));
                }
                if key == Key::Dot && !dot {
                    self.pending = Some(Pending::Label { dot: true });
                }
                None
            }
            Pending::Solve { dot } => {
                if let Some(label) = label_of(key, dot) {
                    return Some(Op::Solve(label));
                }
                if key == Key::Dot && !dot {
                    self.pending = Some(Pending::Solve { dot: true });
                }
                None
            }
            Pending::Integrate { dot } => {
                if let Some(label) = label_of(key, dot) {
                    return Some(Op::Integrate(label));
                }
                if key == Key::Dot && !dot {
                    self.pending = Some(Pending::Integrate { dot: true });
                }
                None
            }
            Pending::Test => Some(Op::Test(Test::from_digit(key.digit()?))),
            Pending::Flag(kind) => {
                let flag = if key == Key::Tan {
                    FlagArg::Indirect
                } else {
                    FlagArg::Number(key.digit()?)
                };
                Some(match kind {
                    FlagKind::Set => Op::SetFlag(flag),
                    FlagKind::Clear => Op::ClearFlag(flag),
                    FlagKind::Test => Op::TestFlag(flag),
                })
            }
            Pending::Register { kind, dot } => {
                let reg = match key {
                    Key::Tan if !dot => RegArg::Direct(Reg::I),
                    Key::Cos if !dot => RegArg::Indirect,
                    Key::Dot if !dot => {
                        self.pending = Some(Pending::Register { kind, dot: true });
                        return None;
                    }
                    _ if !dot && MatrixName::from_key(key).is_some() => {
                        RegArg::Matrix(MatrixName::from_key(key)?)
                    }
                    _ => digit_register(key.digit()?, dot),
                };
                Some(match kind {
                    RegisterKind::Exchange => Op::Exchange(reg),
                    RegisterKind::Dse => Op::Dse(reg),
                    RegisterKind::Isg => Op::Isg(reg),
                })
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
            Key::Add | Key::Subtract | Key::Multiply | Key::Divide => {
                ArithOp::from_key(key).map(Op::Arith)
            }
            Key::Sqrt | Key::Ex | Key::TenX | Key::Yx | Key::Reciprocal => {
                if self.user {
                    label_call(key)
                } else {
                    label_function(key)
                }
            }
            Key::Sin => Some(Op::Monadic(MonadicFn::Sin)),
            Key::Cos => Some(Op::Monadic(MonadicFn::Cos)),
            Key::Tan => Some(Op::Monadic(MonadicFn::Tan)),
            Key::SigmaPlus => Some(Op::Stat(StatFn::Add)),
            Key::SwapXY => Some(Op::SwapXY),
            Key::RollDown => Some(Op::RollDown),
            Key::Backspace => Some(Op::Backspace),
            Key::RunStop => Some(Op::RunStop),
            Key::Sst => Some(Op::SingleStep),
            Key::Gto | Key::Gsb => {
                self.pending = Some(Pending::Target {
                    gsb: key == Key::Gsb,
                    dot: false,
                });
                None
            }
            Key::Sto | Key::Rcl => {
                self.pending = Some(Pending::Memory {
                    recall: key == Key::Rcl,
                    arith: None,
                    dot: false,
                });
                None
            }
            _ => None,
        }
    }

    fn gold(&mut self, key: Key) -> Option<Op> {
        if let Some(kind) = FormatKind::from_key(key) {
            self.pending = Some(Pending::Notation(kind));
            return None;
        }
        let pending = match key {
            Key::Gto => Pending::Hyp { inverse: false },
            Key::Sst => Pending::Label { dot: false },
            Key::Sin => Pending::Dim,
            Key::Chs => Pending::MatrixFn,
            Key::Eex => Pending::Result,
            Key::Tan => return Some(Op::MakeComplex),
            Key::Cos => return Some(Op::ShowImaginary),
            Key::Subtract => return Some(Op::SwapReIm),
            Key::Divide => Pending::Solve { dot: false },
            Key::Multiply => Pending::Integrate { dot: false },
            Key::D4 => Pending::Register {
                kind: RegisterKind::Exchange,
                dot: false,
            },
            Key::D5 => Pending::Register {
                kind: RegisterKind::Dse,
                dot: false,
            },
            Key::D6 => Pending::Register {
                kind: RegisterKind::Isg,
                dot: false,
            },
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
            Key::RunStop => return Some(Op::Pause),
            Key::RollDown => return Some(Op::ClearProgram),
            Key::Rcl => return Some(Op::UserMode),
            Key::Sqrt | Key::Ex | Key::TenX | Key::Yx | Key::Reciprocal => {
                return if self.user {
                    label_function(key)
                } else {
                    label_call(key)
                };
            }
            _ => return None,
        };
        self.pending = Some(pending);
        None
    }

    fn blue(&mut self, key: Key) -> Option<Op> {
        let pending = match key {
            Key::Gto => Pending::Hyp { inverse: true },
            Key::Subtract => Pending::Test,
            Key::D4 => Pending::Flag(FlagKind::Set),
            Key::D5 => Pending::Flag(FlagKind::Clear),
            Key::D6 => Pending::Flag(FlagKind::Test),
            _ => return blue(key),
        };
        self.pending = Some(pending);
        None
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
        Key::Gsb => Some(Op::Rtn),
        Key::Divide => Some(Op::Test(Test::XLeY)),
        Key::Multiply => Some(Op::Test(Test::XEqZero)),
        Key::RunStop => Some(Op::ProgramMode),
        Key::Sst => Some(Op::BackStep),
        Key::Rcl => Some(Op::MemoryStatus),
        _ => None,
    }
}

/// Returns the op for the function printed on one of the keys √x, eˣ, 10ˣ, yˣ and 1/x.
fn label_function(key: Key) -> Option<Op> {
    match key {
        Key::Sqrt => Some(Op::Monadic(MonadicFn::Sqrt)),
        Key::Ex => Some(Op::Monadic(MonadicFn::Exp)),
        Key::TenX => Some(Op::Monadic(MonadicFn::Exp10)),
        Key::Yx => Some(Op::Dyadic(DyadicFn::Power)),
        Key::Reciprocal => Some(Op::Monadic(MonadicFn::Reciprocal)),
        _ => None,
    }
}

/// Returns `GSB A` to `GSB E` for the key labelled with that letter.
fn label_call(key: Key) -> Option<Op> {
    label_of(key, false).map(|label| Op::Gsb(Target::Label(label)))
}

/// Returns the register `n` or `.n` named by a digit key.
fn digit_register(n: Digit, dot: bool) -> RegArg {
    RegArg::Direct(if dot {
        Reg::dotted(n)
    } else {
        Reg::numbered(n)
    })
}

/// Returns the label named by a key: a digit (`.n` after a dot), or one of A to E.
fn label_of(key: Key, dot: bool) -> Option<Label> {
    if let Some(n) = key.digit() {
        return if dot {
            Some(Label::dotted(n))
        } else {
            Some(Label::numbered(n))
        };
    }
    if dot {
        return None;
    }
    MatrixName::from_key(key).map(Label::from)
}

/// Returns the operand of `DIM` selected by COS, TAN or one of the matrix keys A to E.
fn dim_arg(key: Key) -> Option<DimArg> {
    match key {
        Key::Cos => Some(DimArg::Registers),
        Key::Tan => Some(DimArg::Indirect),
        _ => MatrixName::from_key(key).map(DimArg::Matrix),
    }
}

/// Returns the STO or RCL op for a register.
///
/// With USER mode on, a plain STO or RCL of a matrix letter or `(i)` is the "User" form
/// (Owner's Handbook p. 176).
fn memory_op(recall: bool, arith: Option<ArithOp>, reg: RegArg, user: bool) -> Op {
    let element = match reg {
        RegArg::Matrix(name) if user => Some(ElementArg::Matrix(name)),
        RegArg::Indirect if user => Some(ElementArg::Indirect),
        _ => None,
    };
    match (recall, arith, element) {
        (false, None, Some(e)) => Op::StoUser(e),
        (true, None, Some(e)) => Op::RclUser(e),
        (false, None, None) => Op::Sto(reg),
        (false, Some(a), _) => Op::StoArith(a, reg),
        (true, None, None) => Op::Rcl(reg),
        (true, Some(a), _) => Op::RclArith(a, reg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;

    type FlagOp = fn(FlagArg) -> Op;
    type RegOp = fn(RegArg) -> Op;

    const SQRT_KEYS: [Key; 5] = [Key::Sqrt, Key::Ex, Key::TenX, Key::Yx, Key::Reciprocal];

    fn reg_n(n: u8) -> RegArg {
        RegArg::Direct(Reg::numbered(Digit::new(n).unwrap()))
    }

    fn reg_dot(n: u8) -> RegArg {
        RegArg::Direct(Reg::dotted(Digit::new(n).unwrap()))
    }

    fn lbl(n: u8) -> Label {
        Label::numbered(Digit::new(n).unwrap())
    }

    fn lbl_letter(n: u8) -> Label {
        Label::from_index(20 + n).unwrap()
    }

    fn run(keys: &[Key]) -> Vec<Op> {
        let mut p = Parser::default();
        keys.iter().filter_map(|&k| p.feed(k)).collect()
    }

    #[test]
    fn sto_arith_dot_register() {
        let reg = RegArg::Direct(Reg::dotted(Digit::D3));
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::Dot, Key::D3]),
            vec![Op::StoArith(ArithOp::Add, reg)]
        );
        assert_eq!(run(&[Key::Rcl, Key::D2]), vec![Op::Rcl(reg_n(2))]);
    }

    #[test]
    fn prefixes_switch_and_cancel() {
        assert_eq!(run(&[Key::F, Key::G, Key::Enter]), vec![Op::LastX]);
        assert_eq!(
            run(&[Key::G, Key::F, Key::D7, Key::D2]),
            vec![Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2))]
        );
        // ON ends the prefix without doing anything.
        assert_eq!(run(&[Key::F, Key::On, Key::Enter]), vec![Op::Enter]);
        // A key that does not fit after the `f` cancels the pending STO and is handled as
        // if it followed that `f`: `f 1` is →R.
        assert_eq!(
            run(&[Key::Sto, Key::F, Key::D1, Key::D2]),
            vec![Op::ToRect, Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::D1, Key::D2]),
            vec![Op::Sto(reg_n(1)), Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::Tan]),
            vec![Op::Sto(RegArg::Direct(Reg::I))]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::F, Key::Tan]),
            vec![Op::Rcl(RegArg::Direct(Reg::I))]
        );
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::Tan]),
            vec![Op::StoArith(ArithOp::Add, RegArg::Direct(Reg::I))]
        );
        assert_eq!(run(&[Key::F, Key::Backspace]), vec![Op::ClearPrefix]);
    }

    /// Measured on an original HP-15C (2026-12-09), checks 31 and 31b: a key that does not
    /// fit after a pending instruction cancels it and is then recorded as itself.
    #[test]
    fn a_key_that_does_not_fit_is_handled_afresh() {
        let sin = vec![Op::Monadic(MonadicFn::Sin)];
        assert_eq!(run(&[Key::Rcl, Key::Dot, Key::Sin]), sin);
        assert_eq!(run(&[Key::Gto, Key::Sin]), sin);
        assert_eq!(run(&[Key::F, Key::D7, Key::Sin]), sin);
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Tan]),
            vec![Op::Monadic(MonadicFn::Tan)]
        );
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::Tan]),
            vec![Op::Monadic(MonadicFn::Tan)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::Dot, Key::Sin, Key::D7]),
            vec![sin[0], Op::Digit(Digit::D7)]
        );
        // After the f inside the instruction the key is handled as if it followed that f:
        // `GTO f SIN` starts DIM, which the √x completes (checks 41 and 65 in
        // docs/checks-round3.md, measured on an original HP-15C, 2026-12-12).
        assert_eq!(run(&[Key::Gto, Key::F, Key::Sin]), vec![]);
        assert_eq!(
            run(&[Key::Gto, Key::F, Key::Sin, Key::Sqrt]),
            vec![Op::Dim(DimArg::Matrix(MatrixName::A))]
        );
        // A fresh f or g starts its prefix, and the cancelling key keeps no prefix.
        assert_eq!(
            run(&[Key::Gto, Key::G, Key::Sin]),
            vec![Op::Monadic(MonadicFn::Asin)]
        );
        assert_eq!(
            run(&[Key::Gto, Key::F, Key::F, Key::D7, Key::D2]),
            vec![Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2))]
        );
        // ← only cancels, also after the f inside the instruction; ON resets.
        assert_eq!(
            run(&[Key::Gto, Key::Backspace, Key::D1]),
            vec![Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::Gto, Key::F, Key::Backspace, Key::D1]),
            vec![Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::Gto, Key::On, Key::D1]),
            vec![Op::Digit(Digit::D1)]
        );
        // A fresh f then ← is CLEAR PREFIX.
        assert_eq!(
            run(&[Key::Gto, Key::Sin, Key::F, Key::Backspace]),
            vec![sin[0], Op::ClearPrefix]
        );
    }

    #[test]
    fn feed_checked_reports_a_cancelled_instruction() {
        let mut p = Parser::default();
        assert_eq!(p.feed_checked(Key::Sto), (None, false));
        assert_eq!(
            p.feed_checked(Key::Sin),
            (Some(Op::Monadic(MonadicFn::Sin)), true)
        );
        assert!(p.is_idle());
        assert_eq!(p.feed_checked(Key::Sto), (None, false));
        assert_eq!(p.feed_checked(Key::Backspace), (None, true));
        assert_eq!(p.feed_checked(Key::Sto), (None, false));
        assert_eq!(p.feed_checked(Key::D1), (Some(Op::Sto(reg_n(1))), false));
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
        // Any other key cancels HYP and is then handled as a fresh key.
        assert_eq!(
            run(&[Key::F, Key::Gto, Key::D5, Key::D6]),
            vec![Op::Digit(Digit::D5), Op::Digit(Digit::D6)]
        );
        assert_eq!(
            run(&[Key::G, Key::Gto, Key::Sqrt, Key::Sin]),
            vec![Op::Monadic(MonadicFn::Sqrt), Op::Monadic(MonadicFn::Sin)]
        );
    }

    #[test]
    fn rcl_sigma_plus_key() {
        let recall = vec![Op::Stat(StatFn::Recall)];
        assert_eq!(run(&[Key::Rcl, Key::SigmaPlus]), recall);
        // STO has no such form, and an f, an operator or a dot cancels it: Σ+ is then the
        // fresh key.
        let add = vec![Op::Stat(StatFn::Add)];
        assert_eq!(
            run(&[Key::Rcl, Key::F, Key::SigmaPlus]),
            vec![Op::Stat(StatFn::LinearRegression)]
        );
        assert_eq!(run(&[Key::Sto, Key::SigmaPlus]), add);
        assert_eq!(run(&[Key::Rcl, Key::Add, Key::SigmaPlus]), add);
        assert_eq!(run(&[Key::Rcl, Key::Dot, Key::SigmaPlus]), add);
    }

    #[test]
    fn random_number_register_keys() {
        assert_eq!(run(&[Key::Sto, Key::Enter]), vec![Op::StoRandom]);
        assert_eq!(run(&[Key::Sto, Key::F, Key::Enter]), vec![Op::StoRandom]);
        assert_eq!(run(&[Key::Rcl, Key::Enter]), vec![Op::RclRandom]);
        assert_eq!(run(&[Key::Rcl, Key::F, Key::Enter]), vec![Op::RclRandom]);
        assert_eq!(run(&[Key::F, Key::Enter]), vec![Op::Random]);
        // RAN# takes no operator or dot: ENTER cancels the STO and is then a fresh ENTER.
        assert_eq!(run(&[Key::Sto, Key::Add, Key::Enter]), vec![Op::Enter]);
        assert_eq!(run(&[Key::Sto, Key::Dot, Key::Enter]), vec![Op::Enter]);
        let mut p = Parser::default();
        p.feed(Key::Sto);
        assert!(!p.awaiting_gold_argument());
        p.feed(Key::F);
        assert!(p.awaiting_gold_argument());
    }

    #[test]
    fn on_clears_pending() {
        assert_eq!(
            run(&[Key::Sto, Key::On, Key::D1]),
            vec![Op::Digit(Digit::D1)]
        );
        assert_eq!(run(&[Key::F, Key::On, Key::D1]), vec![Op::Digit(Digit::D1)]);
    }

    #[test]
    fn goto_and_gosub_targets() {
        for (gsb, make) in [
            (false, Op::Gto as fn(Target) -> Op),
            (true, Op::Gsb as fn(Target) -> Op),
        ] {
            let head = if gsb { Key::Gsb } else { Key::Gto };
            assert_eq!(run(&[head, Key::D7]), vec![make(Target::Label(lbl(7)))]);
            assert_eq!(
                run(&[head, Key::Dot, Key::D3]),
                vec![make(Target::Label(Label::dotted(Digit::D3)))]
            );
            for (i, k) in SQRT_KEYS.into_iter().enumerate() {
                let want = make(Target::Label(lbl_letter(i as u8)));
                assert_eq!(run(&[head, k]), vec![want]);
                assert_eq!(run(&[head, Key::F, k]), vec![want]);
            }
            assert_eq!(run(&[head, Key::Tan]), vec![make(Target::Indirect)]);
            assert_eq!(run(&[head, Key::F, Key::Tan]), vec![make(Target::Indirect)]);
            // Invalid keys cancel and are then handled as fresh keys.
            assert_eq!(
                run(&[head, Key::Cos, Key::D1]),
                vec![Op::Monadic(MonadicFn::Cos), Op::Digit(Digit::D1)]
            );
            assert_eq!(
                run(&[head, Key::Dot, Key::Tan, Key::D1]),
                vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D1)]
            );
            assert_eq!(run(&[head, Key::Dot, Key::Dot]), vec![Op::DecimalPoint]);
            assert_eq!(
                run(&[head, Key::F, Key::D1, Key::D2]),
                vec![Op::ToRect, Op::Digit(Digit::D2)]
            );
            // A fresh f starts its prefix: f 2 is →H.MS.
            assert_eq!(
                run(&[head, Key::F, Key::F, Key::D2]),
                vec![Op::Monadic(MonadicFn::ToHms)]
            );
            assert_eq!(
                run(&[head, Key::Dot, Key::F, Key::D2]),
                vec![Op::Monadic(MonadicFn::ToHms)]
            );
            // After the f inside the instruction the key is handled as if it followed
            // that f: f SIN is DIM, which waits for its matrix (check 41 in
            // docs/checks-round3.md, measured for GTO; GSB is *unverified*).
            assert_eq!(
                run(&[head, Key::F, Key::Sin, Key::Sqrt]),
                vec![Op::Dim(DimArg::Matrix(MatrixName::A))]
            );
            assert_eq!(run(&[head, Key::Sin]), vec![Op::Monadic(MonadicFn::Sin)]);
        }
        // CHS nnn is only for GTO.
        assert_eq!(
            run(&[Key::Gsb, Key::Chs, Key::D1]),
            vec![Op::Chs, Op::Digit(Digit::D1)]
        );
    }

    #[test]
    fn goto_line() {
        assert_eq!(
            run(&[Key::Gto, Key::Chs, Key::D0, Key::D1, Key::D2]),
            vec![Op::GotoLine(LineNumber::new(12).unwrap())]
        );
        assert_eq!(
            run(&[Key::Gto, Key::Chs, Key::D9, Key::D9, Key::D9, Key::D5]),
            vec![
                Op::GotoLine(LineNumber::new(999).unwrap()),
                Op::Digit(Digit::D5)
            ]
        );
        // A non-digit cancels, and is then handled as a fresh key.
        assert_eq!(
            run(&[Key::Gto, Key::Chs, Key::D1, Key::Tan, Key::D2]),
            vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::Gto, Key::Chs, Key::F, Key::D1, Key::D2]),
            vec![Op::ToRect, Op::Digit(Digit::D2)]
        );
    }

    #[test]
    fn labels() {
        assert_eq!(run(&[Key::F, Key::Sst, Key::D4]), vec![Op::Label(lbl(4))]);
        assert_eq!(
            run(&[Key::F, Key::Sst, Key::Dot, Key::D1]),
            vec![Op::Label(Label::dotted(Digit::D1))]
        );
        for (i, k) in SQRT_KEYS.into_iter().enumerate() {
            let want = Op::Label(lbl_letter(i as u8));
            assert_eq!(run(&[Key::F, Key::Sst, k]), vec![want]);
            assert_eq!(run(&[Key::F, Key::Sst, Key::F, k]), vec![want]);
        }
        // I is not a label: the key is then a fresh key.
        assert_eq!(
            run(&[Key::F, Key::Sst, Key::Tan, Key::D1]),
            vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Sst, Key::F, Key::Tan]),
            vec![Op::MakeComplex]
        );
        assert_eq!(
            run(&[Key::F, Key::Sst, Key::Dot, Key::Sqrt]),
            vec![Op::Monadic(MonadicFn::Sqrt)]
        );
    }

    #[test]
    fn return_run_stop_pause_and_tests() {
        assert_eq!(run(&[Key::G, Key::Gsb]), vec![Op::Rtn]);
        assert_eq!(run(&[Key::RunStop]), vec![Op::RunStop]);
        assert_eq!(run(&[Key::F, Key::RunStop]), vec![Op::Pause]);
        assert_eq!(run(&[Key::G, Key::Divide]), vec![Op::Test(Test::XLeY)]);
        assert_eq!(run(&[Key::G, Key::Multiply]), vec![Op::Test(Test::XEqZero)]);
        let digits = [
            Key::D0,
            Key::D1,
            Key::D2,
            Key::D3,
            Key::D4,
            Key::D5,
            Key::D6,
            Key::D7,
            Key::D8,
            Key::D9,
        ];
        let tests = [
            Test::XNeZero,
            Test::XGtZero,
            Test::XLtZero,
            Test::XGeZero,
            Test::XLeZero,
            Test::XEqY,
            Test::XNeY,
            Test::XGtY,
            Test::XLtY,
            Test::XGeY,
        ];
        for (k, t) in digits.into_iter().zip(tests) {
            assert_eq!(run(&[Key::G, Key::Subtract, k]), vec![Op::Test(t)]);
        }
        assert_eq!(
            run(&[Key::G, Key::Subtract, Key::Tan, Key::D1]),
            vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D1)]
        );
        // The f is the one inside TEST, and the 1 a fresh key.
        assert_eq!(
            run(&[Key::G, Key::Subtract, Key::F, Key::D1]),
            vec![Op::ToRect]
        );
    }

    #[test]
    fn flags() {
        let kinds: [(Key, FlagOp); 3] = [
            (Key::D4, Op::SetFlag),
            (Key::D5, Op::ClearFlag),
            (Key::D6, Op::TestFlag),
        ];
        for (key, make) in kinds {
            assert_eq!(
                run(&[Key::G, key, Key::D3]),
                vec![make(FlagArg::Number(Digit::D3))]
            );
            assert_eq!(run(&[Key::G, key, Key::Tan]), vec![make(FlagArg::Indirect)]);
            assert_eq!(
                run(&[Key::G, key, Key::F, Key::Tan]),
                vec![make(FlagArg::Indirect)]
            );
            assert_eq!(
                run(&[Key::G, key, Key::Cos, Key::D1]),
                vec![Op::Monadic(MonadicFn::Cos), Op::Digit(Digit::D1)]
            );
            assert_eq!(
                run(&[Key::G, key, Key::Dot, Key::D1]),
                vec![Op::DecimalPoint, Op::Digit(Digit::D1)]
            );
            assert_eq!(run(&[Key::G, key, Key::F, Key::D1]), vec![Op::ToRect]);
        }
    }

    #[test]
    fn exchange_dse_isg() {
        let kinds: [(Key, RegOp); 3] = [
            (Key::D4, Op::Exchange),
            (Key::D5, Op::Dse),
            (Key::D6, Op::Isg),
        ];
        for (key, make) in kinds {
            assert_eq!(run(&[Key::F, key, Key::D7]), vec![make(reg_n(7))]);
            assert_eq!(
                run(&[Key::F, key, Key::Dot, Key::D2]),
                vec![make(reg_dot(2))]
            );
            assert_eq!(
                run(&[Key::F, key, Key::Tan]),
                vec![make(RegArg::Direct(Reg::I))]
            );
            assert_eq!(run(&[Key::F, key, Key::Cos]), vec![make(RegArg::Indirect)]);
            assert_eq!(
                run(&[Key::F, key, Key::F, Key::Tan]),
                vec![make(RegArg::Direct(Reg::I))]
            );
            assert_eq!(
                run(&[Key::F, key, Key::F, Key::Cos]),
                vec![make(RegArg::Indirect)]
            );
            // Cancelled by an invalid key, which is then a fresh key.
            assert_eq!(
                run(&[Key::F, key, Key::Sin, Key::D1]),
                vec![Op::Monadic(MonadicFn::Sin), Op::Digit(Digit::D1)]
            );
            assert_eq!(
                run(&[Key::F, key, Key::Dot, Key::Tan, Key::D1]),
                vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D1)]
            );
            assert_eq!(
                run(&[Key::F, key, Key::Dot, Key::Cos]),
                vec![Op::Monadic(MonadicFn::Cos)]
            );
            assert_eq!(
                run(&[Key::F, key, Key::F, Key::D1, Key::D2]),
                vec![Op::ToRect, Op::Digit(Digit::D2)]
            );
        }
    }

    #[test]
    fn indirect_memory_registers() {
        assert_eq!(run(&[Key::Sto, Key::Cos]), vec![Op::Sto(RegArg::Indirect)]);
        assert_eq!(
            run(&[Key::Sto, Key::F, Key::Cos]),
            vec![Op::Sto(RegArg::Indirect)]
        );
        assert_eq!(run(&[Key::Rcl, Key::Cos]), vec![Op::Rcl(RegArg::Indirect)]);
        assert_eq!(
            run(&[Key::Sto, Key::Multiply, Key::Cos]),
            vec![Op::StoArith(ArithOp::Mul, RegArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::Divide, Key::F, Key::Cos]),
            vec![Op::RclArith(ArithOp::Div, RegArg::Indirect)]
        );
        // Not after a dot.
        assert_eq!(
            run(&[Key::Sto, Key::Dot, Key::Cos, Key::D1]),
            vec![Op::Monadic(MonadicFn::Cos), Op::Digit(Digit::D1)]
        );
    }

    #[test]
    fn complex_keys() {
        assert_eq!(run(&[Key::F, Key::Tan]), vec![Op::MakeComplex]);
        assert_eq!(run(&[Key::F, Key::Subtract]), vec![Op::SwapReIm]);
        assert_eq!(run(&[Key::F, Key::Cos]), vec![Op::ShowImaginary]);
        // The plain and g keys are unchanged.
        assert_eq!(run(&[Key::Tan]), vec![Op::Monadic(MonadicFn::Tan)]);
        assert_eq!(run(&[Key::Subtract]), vec![Op::Arith(ArithOp::Sub)]);
        assert_eq!(run(&[Key::G, Key::Cos]), vec![Op::Monadic(MonadicFn::Acos)]);
        // After a pending STO, f TAN and f COS stay the I and (i) arguments.
        assert_eq!(
            run(&[Key::Sto, Key::F, Key::Tan]),
            vec![Op::Sto(RegArg::Direct(Reg::I))]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::F, Key::Cos]),
            vec![Op::Rcl(RegArg::Indirect)]
        );
    }

    #[test]
    fn dim_and_recall_dim() {
        assert_eq!(
            run(&[Key::F, Key::Sin, Key::Cos]),
            vec![Op::Dim(DimArg::Registers)]
        );
        assert_eq!(
            run(&[Key::F, Key::Sin, Key::F, Key::Cos]),
            vec![Op::Dim(DimArg::Registers)]
        );
        assert_eq!(
            run(&[Key::F, Key::Sin, Key::D1, Key::D2]),
            vec![Op::Digit(Digit::D1), Op::Digit(Digit::D2)]
        );
        assert_eq!(run(&[Key::F, Key::Sin, Key::Eex]), vec![Op::Eex]);
        assert_eq!(
            run(&[Key::Rcl, Key::Sin, Key::Cos]),
            vec![Op::RclDim(DimArg::Registers)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::F, Key::Sin, Key::Cos]),
            vec![Op::RclDim(DimArg::Registers)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::Sin, Key::F, Key::Cos]),
            vec![Op::RclDim(DimArg::Registers)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::Sin, Key::Tan, Key::D1]),
            vec![Op::RclDim(DimArg::Indirect), Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Sin, Key::Tan]),
            vec![Op::Dim(DimArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::F, Key::Sin, Key::F, Key::Tan]),
            vec![Op::Dim(DimArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::F, Key::Sin, Key::F, Key::Tan]),
            vec![Op::RclDim(DimArg::Indirect)]
        );
        // Not with an operator, a dot or STO.
        assert_eq!(
            run(&[Key::Rcl, Key::Add, Key::Sin, Key::Cos]),
            vec![Op::Monadic(MonadicFn::Sin), Op::Monadic(MonadicFn::Cos)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::Dot, Key::Sin, Key::Cos]),
            vec![Op::Monadic(MonadicFn::Sin), Op::Monadic(MonadicFn::Cos)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::Sin, Key::Cos]),
            vec![Op::Monadic(MonadicFn::Sin), Op::Monadic(MonadicFn::Cos)]
        );
    }

    #[test]
    fn matrix_keys() {
        // After a plain STO or RCL, `f CHS` and `f EEX` are the MATRIX and RESULT
        // arguments. After any other instruction the `f` cancels it, and the key is then
        // handled as if pressed right after that `f`: `GTO f CHS` starts MATRIX (check 65
        // in docs/checks-round3.md, measured on an original HP-15C, 2026-12-12, for GTO;
        // the other instructions are *unverified*).
        assert_eq!(
            run(&[Key::Gto, Key::F, Key::Chs, Key::D0, Key::D0, Key::D2]),
            vec![
                Op::Matrix(MatrixFn::ClearAll),
                Op::Digit(Digit::D0),
                Op::Digit(Digit::D2)
            ]
        );
        for head in [
            vec![Key::Gto],
            vec![Key::Gsb],
            vec![Key::Sto, Key::Add],
            vec![Key::F, Key::Sin],
            vec![Key::Rcl, Key::Sin],
            vec![Key::F, Key::D7],
            vec![Key::F, Key::D4],
            vec![Key::G, Key::D4],
            vec![Key::G, Key::Subtract],
            vec![Key::F, Key::Sst],
            vec![Key::Sto, Key::Chs],
            vec![Key::F, Key::Eex],
        ] {
            for key in [Key::Chs, Key::Eex] {
                let mut keys = head.clone();
                keys.extend([Key::F, key, Key::D1]);
                // `f CHS` starts MATRIX, which the 1 completes; `f EEX` starts RESULT,
                // which the 1 cancels and which then is a digit.
                let expected = if key == Key::Chs {
                    vec![Op::Matrix(MatrixFn::from_digit(Digit::D1))]
                } else {
                    vec![Op::Digit(Digit::D1)]
                };
                assert_eq!(run(&keys), expected, "{keys:?}");
            }
        }
        use MatrixName::{A, B, C, D, E};
        let letters = [
            (Key::Sqrt, A),
            (Key::Ex, B),
            (Key::TenX, C),
            (Key::Yx, D),
            (Key::Reciprocal, E),
        ];
        for (key, name) in letters {
            // f DIM, RCL DIM, RCL MATRIX, STO MATRIX and f RESULT, with and without f.
            assert_eq!(
                run(&[Key::F, Key::Sin, key]),
                vec![Op::Dim(DimArg::Matrix(name))]
            );
            assert_eq!(
                run(&[Key::F, Key::Sin, Key::F, key]),
                vec![Op::Dim(DimArg::Matrix(name))]
            );
            assert_eq!(
                run(&[Key::Rcl, Key::Sin, key]),
                vec![Op::RclDim(DimArg::Matrix(name))]
            );
            assert_eq!(
                run(&[Key::Rcl, Key::F, Key::Sin, key]),
                vec![Op::RclDim(DimArg::Matrix(name))]
            );
            assert_eq!(run(&[Key::Rcl, Key::Chs, key]), vec![Op::RclMatrix(name)]);
            assert_eq!(
                run(&[Key::Rcl, Key::F, Key::Chs, Key::F, key]),
                vec![Op::RclMatrix(name)]
            );
            assert_eq!(run(&[Key::Sto, Key::Chs, key]), vec![Op::StoMatrix(name)]);
            assert_eq!(
                run(&[Key::Sto, Key::F, Key::Chs, key]),
                vec![Op::StoMatrix(name)]
            );
            assert_eq!(run(&[Key::F, Key::Eex, key]), vec![Op::SetResult(name)]);
            assert_eq!(
                run(&[Key::F, Key::Eex, Key::F, key]),
                vec![Op::SetResult(name)]
            );
        }
        // STO RESULT and RCL RESULT, with and without f.
        assert_eq!(run(&[Key::Sto, Key::Eex]), vec![Op::StoResult]);
        assert_eq!(run(&[Key::Sto, Key::F, Key::Eex]), vec![Op::StoResult]);
        assert_eq!(run(&[Key::Rcl, Key::Eex]), vec![Op::RclResult]);
        assert_eq!(run(&[Key::Rcl, Key::F, Key::Eex]), vec![Op::RclResult]);
        // MATRIX 0 to 9, and nothing else after it. An `f` cancels it, as it does HYP.
        for n in 0..=9 {
            let d = Digit::new(n).unwrap();
            let key = Key::from_digit(d);
            let f = MatrixFn::from_digit(d);
            assert_eq!(run(&[Key::F, Key::Chs, key]), vec![Op::Matrix(f)]);
        }
        assert_eq!(
            run(&[Key::F, Key::Chs, Key::Sqrt, Key::D2]),
            vec![Op::Monadic(MonadicFn::Sqrt), Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::F, Key::Chs, Key::F, Key::D1, Key::D2]),
            vec![Op::ToRect, Op::Digit(Digit::D2)]
        );
        // Invalid keys cancel the instruction and are then fresh keys.
        assert_eq!(
            run(&[Key::Sto, Key::Chs, Key::D1, Key::D2]),
            vec![Op::Digit(Digit::D1), Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::Sto, Key::Chs, Key::Tan, Key::D2]),
            vec![Op::Monadic(MonadicFn::Tan), Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::Sin, Key::Chs, Key::D2]),
            vec![Op::Chs, Op::Digit(Digit::D2)]
        );
        // No operator or dot between STO or RCL and MATRIX or RESULT.
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::Chs, Key::Sqrt]),
            vec![Op::Chs, Op::Monadic(MonadicFn::Sqrt)]
        );
        assert_eq!(run(&[Key::Rcl, Key::Dot, Key::Eex]), vec![Op::Eex]);
        // STO A to E is element access (see `matrix_elements`).
        assert_eq!(
            run(&[Key::Sto, Key::Sqrt]),
            vec![Op::Sto(RegArg::Matrix(MatrixName::A))]
        );
        // The f annunciator shows after STO MATRIX f, but not after MATRIX f.
        let mut p = Parser::default();
        for key in [Key::Sto, Key::Chs, Key::F] {
            p.feed(key);
        }
        assert!(p.awaiting_gold_argument());
        let mut p = Parser::default();
        for key in [Key::F, Key::Chs, Key::F] {
            p.feed(key);
        }
        assert!(!p.awaiting_gold_argument());
    }

    #[test]
    fn matrix_elements() {
        use MatrixName::{A, B, C, D, E};
        let letters = [
            (Key::Sqrt, A),
            (Key::Ex, B),
            (Key::TenX, C),
            (Key::Yx, D),
            (Key::Reciprocal, E),
        ];
        for (key, name) in letters {
            let m = RegArg::Matrix(name);
            let e = ElementArg::Matrix(name);
            assert_eq!(run(&[Key::Sto, key]), vec![Op::Sto(m)]);
            assert_eq!(run(&[Key::Sto, Key::F, key]), vec![Op::Sto(m)]);
            assert_eq!(run(&[Key::Rcl, key]), vec![Op::Rcl(m)]);
            assert_eq!(
                run(&[Key::Sto, Key::Add, key]),
                vec![Op::StoArith(ArithOp::Add, m)]
            );
            assert_eq!(
                run(&[Key::Rcl, Key::Divide, Key::F, key]),
                vec![Op::RclArith(ArithOp::Div, m)]
            );
            assert_eq!(run(&[Key::Sto, Key::G, key]), vec![Op::StoRowCol(e)]);
            assert_eq!(run(&[Key::Rcl, Key::G, key]), vec![Op::RclRowCol(e)]);
            for (k, make) in [
                (Key::D4, Op::Exchange as fn(RegArg) -> Op),
                (Key::D5, Op::Dse),
                (Key::D6, Op::Isg),
            ] {
                assert_eq!(run(&[Key::F, k, key]), vec![make(m)]);
                assert_eq!(run(&[Key::F, k, Key::F, key]), vec![make(m)]);
            }
            // Not after a dot.
            assert_eq!(
                run(&[Key::Sto, Key::Dot, key, Key::D1]),
                vec![label_function(key).unwrap(), Op::Digit(Digit::D1)]
            );
        }
        assert_eq!(
            run(&[Key::Sto, Key::G, Key::Cos]),
            vec![Op::StoRowCol(ElementArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::Rcl, Key::G, Key::Cos]),
            vec![Op::RclRowCol(ElementArg::Indirect)]
        );
        // After STO g only A to E and (i) are valid, and neither f nor an operator may
        // come between: the key cancels STO and is then a fresh key. A fresh f or g starts
        // its prefix, so the 7 is FIX's argument (no op yet) or g 7, DEG.
        let seven = Op::Digit(Digit::D7);
        for (bad, fresh) in [
            (Key::Tan, vec![Op::Monadic(MonadicFn::Tan), seven]),
            (Key::D1, vec![Op::Digit(Digit::D1), seven]),
            (Key::Sin, vec![Op::Monadic(MonadicFn::Sin), seven]),
            (Key::F, vec![]),
            (Key::G, vec![Op::SetAngle(AngleMode::Deg)]),
            (Key::RunStop, vec![Op::RunStop, seven]),
        ] {
            assert_eq!(run(&[Key::Sto, Key::G, bad, Key::D7]), fresh, "{bad:?}");
        }
        assert_eq!(
            run(&[Key::Sto, Key::Add, Key::G, Key::Sqrt]),
            vec![Op::Monadic(MonadicFn::Square)]
        );
    }

    #[test]
    fn user_mode_makes_the_user_forms() {
        let mut p = Parser::default();
        p.toggle_user();
        let mut run_user =
            |keys: &[Key]| -> Vec<Op> { keys.iter().filter_map(|&k| p.feed(k)).collect() };
        let a = ElementArg::Matrix(MatrixName::A);
        assert_eq!(run_user(&[Key::Sto, Key::Sqrt]), vec![Op::StoUser(a)]);
        assert_eq!(
            run_user(&[Key::Rcl, Key::F, Key::Sqrt]),
            vec![Op::RclUser(a)]
        );
        assert_eq!(
            run_user(&[Key::Sto, Key::Cos]),
            vec![Op::StoUser(ElementArg::Indirect)]
        );
        assert_eq!(
            run_user(&[Key::Rcl, Key::Cos]),
            vec![Op::RclUser(ElementArg::Indirect)]
        );
        // Everything else is as without USER mode.
        assert_eq!(run_user(&[Key::Sto, Key::D1]), vec![Op::Sto(reg_n(1))]);
        assert_eq!(
            run_user(&[Key::Sto, Key::Tan]),
            vec![Op::Sto(RegArg::Direct(Reg::I))]
        );
        assert_eq!(
            run_user(&[Key::Sto, Key::Add, Key::Sqrt]),
            vec![Op::StoArith(ArithOp::Add, RegArg::Matrix(MatrixName::A))]
        );
        assert_eq!(
            run_user(&[Key::Sto, Key::G, Key::Sqrt]),
            vec![Op::StoRowCol(a)]
        );
        assert_eq!(
            run_user(&[Key::F, Key::D4, Key::Sqrt]),
            vec![Op::Exchange(RegArg::Matrix(MatrixName::A))]
        );
    }

    #[test]
    fn indirect_formats() {
        assert_eq!(
            run(&[Key::F, Key::D7, Key::Tan]),
            vec![Op::Format(FormatKind::Fix, FormatArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::F, Key::D8, Key::Tan]),
            vec![Op::Format(FormatKind::Sci, FormatArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::F, Key::D9, Key::F, Key::Tan]),
            vec![Op::Format(FormatKind::Eng, FormatArg::Indirect)]
        );
        assert_eq!(
            run(&[Key::F, Key::D7, Key::Cos, Key::D1]),
            vec![Op::Monadic(MonadicFn::Cos), Op::Digit(Digit::D1)]
        );
        assert_eq!(run(&[Key::F, Key::D7, Key::F, Key::D1]), vec![Op::ToRect]);
    }

    #[test]
    fn non_programmable_keys() {
        assert_eq!(run(&[Key::G, Key::RunStop]), vec![Op::ProgramMode]);
        assert_eq!(run(&[Key::Sst]), vec![Op::SingleStep]);
        assert_eq!(run(&[Key::G, Key::Sst]), vec![Op::BackStep]);
        assert_eq!(run(&[Key::G, Key::Rcl]), vec![Op::MemoryStatus]);
        assert_eq!(run(&[Key::F, Key::RollDown]), vec![Op::ClearProgram]);
        assert_eq!(run(&[Key::F, Key::Rcl]), vec![Op::UserMode]);
    }

    #[test]
    fn f_with_a_to_e_calls_labels() {
        for (i, k) in SQRT_KEYS.into_iter().enumerate() {
            let call = Op::Gsb(Target::Label(lbl_letter(u8::try_from(i).unwrap())));
            assert_eq!(run(&[Key::F, k]), vec![call]);
            // The plain key is still the function, and g is unchanged.
            assert_eq!(run(&[k]).len(), 1);
            assert_ne!(run(&[k]), vec![call]);
        }
        assert_eq!(
            run(&[Key::G, Key::Sqrt]),
            vec![Op::Monadic(MonadicFn::Square)]
        );
    }

    #[test]
    fn user_mode_swaps_a_to_e() {
        let mut p = Parser::default();
        p.toggle_user();
        assert!(p.user_mode());
        for (i, k) in SQRT_KEYS.into_iter().enumerate() {
            let call = Op::Gsb(Target::Label(lbl_letter(u8::try_from(i).unwrap())));
            assert_eq!(p.feed(k), Some(call));
            assert_eq!(p.feed(Key::F), None);
            let function = p.feed(k);
            assert!(function.is_some() && function != Some(call));
        }
        assert_eq!(p.feed(Key::G), None);
        assert_eq!(p.feed(Key::Sqrt), Some(Op::Monadic(MonadicFn::Square)));
        // Abbreviated sequences, reset and ON keep working and keep USER mode.
        assert_eq!(p.feed(Key::Gsb), None);
        assert_eq!(p.feed(Key::F), None);
        assert_eq!(p.feed(Key::Ex), Some(Op::Gsb(Target::Label(lbl_letter(1)))));
        p.feed(Key::Sto);
        p.reset();
        p.feed(Key::On);
        assert!(p.user_mode() && p.is_idle());
        p.toggle_user();
        assert!(!p.user_mode());
    }

    #[test]
    fn abbreviated_label_sequences_with_f() {
        let a = lbl_letter(0);
        assert_eq!(
            run(&[Key::Gsb, Key::F, Key::Sqrt]),
            vec![Op::Gsb(Target::Label(a))]
        );
        assert_eq!(
            run(&[Key::F, Key::Sst, Key::F, Key::Sqrt]),
            vec![Op::Label(a)]
        );
    }

    #[test]
    fn solve_waits_for_a_label() {
        let solve = |n: u8| Op::Solve(Label::from_index(n).unwrap());
        assert_eq!(run(&[Key::F, Key::Divide, Key::D0]), vec![solve(0)]);
        assert_eq!(run(&[Key::F, Key::Divide, Key::D9]), vec![solve(9)]);
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Dot, Key::D2]),
            vec![solve(12)]
        );
        for (i, k) in SQRT_KEYS.into_iter().enumerate() {
            let want = solve(20 + u8::try_from(i).unwrap());
            assert_eq!(run(&[Key::F, Key::Divide, k]), vec![want]);
            // The f of an abbreviated sequence is ignored.
            assert_eq!(run(&[Key::F, Key::Divide, Key::F, k]), vec![want]);
        }
        // The plain divide key is unchanged, and so is g ÷.
        assert_eq!(run(&[Key::Divide]), vec![Op::Arith(ArithOp::Div)]);
        assert_eq!(run(&[Key::G, Key::Divide]), vec![Op::Test(Test::XLeY)]);
    }

    #[test]
    fn solve_cancels_on_a_key_that_is_not_a_label() {
        // I is not accepted; the key cancels SOLVE and is then a fresh key (measured on an
        // original HP-15C, 2026-12-09: `f SOLVE TAN` records TAN).
        let tan = Op::Monadic(MonadicFn::Tan);
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Tan, Key::D1]),
            vec![tan, Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Cos, Key::D1]),
            vec![Op::Monadic(MonadicFn::Cos), Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Chs, Key::D1]),
            vec![Op::Chs, Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::F, Key::Tan, Key::D1]),
            vec![Op::MakeComplex, Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::F, Key::D1, Key::D2]),
            vec![Op::ToRect, Op::Digit(Digit::D2)]
        );
        // A fresh f starts its prefix: f 2 is →H.MS.
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::F, Key::F, Key::D2]),
            vec![Op::Monadic(MonadicFn::ToHms)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Dot, Key::Dot]),
            vec![Op::DecimalPoint]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Dot, Key::Sqrt]),
            vec![Op::Monadic(MonadicFn::Sqrt)]
        );
        assert_eq!(
            run(&[Key::F, Key::Divide, Key::Dot, Key::F, Key::D2]),
            vec![Op::Monadic(MonadicFn::ToHms)]
        );
        let mut p = Parser::default();
        p.feed(Key::F);
        p.feed(Key::Divide);
        p.feed(Key::F);
        assert!(p.awaiting_gold_argument());
        p.feed(Key::On);
        assert!(p.is_idle());
    }

    #[test]
    fn solve_in_user_mode_is_still_f_divide() {
        let mut p = Parser::default();
        p.toggle_user();
        assert_eq!(p.feed(Key::F), None);
        assert_eq!(p.feed(Key::Divide), None);
        // In USER mode the unshifted A key is the label call, but SOLVE A is the same key.
        assert_eq!(p.feed(Key::Sqrt), Some(Op::Solve(Label::A)));
        assert!(p.user_mode());
    }

    #[test]
    fn integrate_waits_for_a_label() {
        let integrate = |n: u8| Op::Integrate(Label::from_index(n).unwrap());
        assert_eq!(run(&[Key::F, Key::Multiply, Key::D0]), vec![integrate(0)]);
        assert_eq!(run(&[Key::F, Key::Multiply, Key::D9]), vec![integrate(9)]);
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::Dot, Key::D2]),
            vec![integrate(12)]
        );
        for (i, k) in SQRT_KEYS.into_iter().enumerate() {
            let want = integrate(20 + u8::try_from(i).unwrap());
            assert_eq!(run(&[Key::F, Key::Multiply, k]), vec![want]);
            // The f of an abbreviated sequence is ignored.
            assert_eq!(run(&[Key::F, Key::Multiply, Key::F, k]), vec![want]);
        }
        // The plain multiply key is unchanged, and so is g ×.
        assert_eq!(run(&[Key::Multiply]), vec![Op::Arith(ArithOp::Mul)]);
        assert_eq!(run(&[Key::G, Key::Multiply]), vec![Op::Test(Test::XEqZero)]);
    }

    #[test]
    fn integrate_cancels_on_a_key_that_is_not_a_label() {
        // I is not accepted; the key cancels ∫ and is then a fresh key (measured on an
        // original HP-15C, 2026-12-09: `f ∫ TAN` records TAN).
        let tan = Op::Monadic(MonadicFn::Tan);
        for (key, fresh) in [
            (Key::Tan, tan),
            (Key::Cos, Op::Monadic(MonadicFn::Cos)),
            (Key::Chs, Op::Chs),
        ] {
            assert_eq!(
                run(&[Key::F, Key::Multiply, key, Key::D1]),
                vec![fresh, Op::Digit(Digit::D1)]
            );
        }
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::F, Key::Tan, Key::D1]),
            vec![Op::MakeComplex, Op::Digit(Digit::D1)]
        );
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::F, Key::D1, Key::D2]),
            vec![Op::ToRect, Op::Digit(Digit::D2)]
        );
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::Dot, Key::Dot]),
            vec![Op::DecimalPoint]
        );
        assert_eq!(
            run(&[Key::F, Key::Multiply, Key::Dot, Key::F, Key::D2]),
            vec![Op::Monadic(MonadicFn::ToHms)]
        );
        let mut p = Parser::default();
        p.feed(Key::F);
        p.feed(Key::Multiply);
        p.feed(Key::F);
        assert!(p.awaiting_gold_argument());
        p.feed(Key::On);
        assert!(p.is_idle());
    }

    #[test]
    fn integrate_in_user_mode_is_still_f_multiply() {
        let mut p = Parser::default();
        p.toggle_user();
        assert_eq!(p.feed(Key::F), None);
        assert_eq!(p.feed(Key::Multiply), None);
        // In USER mode the unshifted A key is the label call, but ∫ A is the same key.
        assert_eq!(p.feed(Key::Sqrt), Some(Op::Integrate(Label::A)));
        assert!(p.user_mode());
    }

    #[test]
    fn gold_flag_and_on() {
        let mut p = Parser::default();
        p.feed(Key::Gto);
        p.feed(Key::F);
        assert!(p.awaiting_gold_argument());
        p.feed(Key::On);
        assert!(!p.awaiting_gold_argument());
        assert!(p.is_idle());
        assert_eq!(
            run(&[Key::Gto, Key::On, Key::D1]),
            vec![Op::Digit(Digit::D1)]
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn tampered_line_state_is_rejected() {
        let mut p = Parser::default();
        p.feed(Key::Gto);
        p.feed(Key::Chs);
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Parser>(&json).unwrap(), p);
        for bad in [
            r#""Line":{"digits":0,"value":60000}"#,
            r#""Line":{"digits":255,"value":0}"#,
            r#""Line":{"digits":3,"value":0}"#,
            r#""Line":{"digits":1,"value":100}"#,
            r#""Line":{"digits":1,"value":50}"#,
            r#""Line":{"digits":0,"value":7}"#,
            r#""Line":{"digits":2,"value":100}"#,
        ] {
            let tampered = json.replace(r#""Line":{"digits":0,"value":0}"#, bad);
            assert_ne!(tampered, json);
            assert!(serde_json::from_str::<Parser>(&tampered).is_err(), "{bad}");
        }
        for good in [
            r#""Line":{"digits":1,"value":5}"#,
            r#""Line":{"digits":2,"value":12}"#,
            r#""Line":{"digits":2,"value":5}"#,
        ] {
            let loaded = json.replace(r#""Line":{"digits":0,"value":0}"#, good);
            let parser = serde_json::from_str::<Parser>(&loaded).unwrap();
            assert!(parser.pending().is_some(), "{good}");
        }
    }
}
