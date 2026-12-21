//! The instruction that waits for its argument.

use crate::digit::Digit;
use crate::op::{ArithOp, FormatKind};
use std::fmt;

/// An instruction whose keys have been pressed but which still waits for its argument,
/// with the argument keys typed so far.
///
/// [`Calculator::pending`](crate::Calculator::pending) returns it. The real HP-15C shows
/// none of this: no annunciator lights for HYP, STO, GTO and the rest, and
/// [`Display`](crate::Display) and [`Annunciators`](crate::Annunciators) are unaffected.
/// A front end may use it as an optional extra, for example to highlight the key it
/// expects next.
///
/// An `f` or `g` prefix on its own is not reported: the annunciator shows it, and
/// [`Calculator::pending`](crate::Calculator::pending) is `None`. Where an `f` may come
/// before the argument (`STO f TAN`), the instruction is still reported and the `f`
/// annunciator lights. Elsewhere, as after `HYP` or after a `.`, `f` cancels the
/// instruction and starts a new prefix.
///
/// The `dot` fields tell whether `.` was typed, so that the next digit is a register or
/// label `.0` to `.9`.
///
/// The `Display` text of a value is the calculator's symbols, such as `STO + .` or
/// `HYP⁻¹`.
///
/// The enum may grow, so match it with a wildcard arm.
///
/// # Examples
///
/// ```
/// use hp15c_core::{ArithOp, Calculator, Pending};
///
/// let mut calc = Calculator::new();
/// calc.press_keys("f GTO")?;
/// assert_eq!(calc.pending(), Some(Pending::Hyp));
/// calc.press_keys("SIN")?;
/// assert_eq!(calc.pending(), None);
///
/// // The value keeps what was typed so far.
/// calc.press_keys("STO + .")?;
/// let pending = calc.pending();
/// assert_eq!(pending, Some(Pending::Store { arith: Some(ArithOp::Add), dot: true }));
/// assert_eq!(pending.map(|p| p.to_string()), Some("STO + .".to_string()));
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Pending {
    /// `STO`, then an optional operator `+`, `-`, `*` or `/`, then an optional `.`.
    Store {
        /// The operator typed so far, if any.
        arith: Option<ArithOp>,
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `RCL`, then an optional operator `+`, `-`, `*` or `/`, then an optional `.`.
    Recall {
        /// The operator typed so far, if any.
        arith: Option<ArithOp>,
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `STO g`: waits for `(i)` or a matrix letter.
    StoreRowCol,
    /// `RCL g`: waits for `(i)` or a matrix letter.
    RecallRowCol,
    /// `STO MATRIX` (`STO CHS`): waits for a matrix letter.
    StoreMatrix,
    /// `RCL MATRIX` (`RCL CHS`): waits for a matrix letter.
    RecallMatrix,
    /// `DIM` (`f SIN`): waits for `(i)`, I or a matrix letter.
    Dim,
    /// `RCL DIM` (`RCL SIN`): waits for `(i)`, I or a matrix letter.
    RecallDim,
    /// `MATRIX` (`f CHS`): waits for its digit, 0 to 9.
    Matrix,
    /// `RESULT` (`f EEX`): waits for a matrix letter.
    Result,
    /// `HYP` (`f GTO`): waits for SIN, COS or TAN.
    Hyp,
    /// `HYP⁻¹` (`g GTO`): waits for SIN, COS or TAN.
    HypInverse,
    /// `FIX`, `SCI` or `ENG` (`f 7`, `f 8`, `f 9`): waits for a digit or I.
    Notation(FormatKind),
    /// `GTO`, then an optional `.`.
    Goto {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `GSB`, then an optional `.`.
    Gosub {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `GTO CHS`: waits for the three digits of a program line; the third completes it.
    ///
    /// Holds the digits typed so far, 0 to 2 of them, as a [`PartialLine`].
    GotoLine(PartialLine),
    /// `LBL` (`f SST`), then an optional `.`.
    Label {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `SOLVE` (`f /`), then an optional `.`.
    Solve {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `∫` (the `∫ˣᵧ` key, `f *`), then an optional `.`.
    Integrate {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `TEST` (`g -`): waits for its digit.
    Test,
    /// `SF` (`g 4`): waits for a flag number or I.
    SetFlag,
    /// `CF` (`g 5`): waits for a flag number or I.
    ClearFlag,
    /// `F?` (`g 6`): waits for a flag number or I.
    IsFlagSet,
    /// `x⇄` (`f 4`), then an optional `.`.
    Exchange {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `DSE` (`f 5`), then an optional `.`.
    Dse {
        /// Whether `.` was typed.
        dot: bool,
    },
    /// `ISG` (`f 6`), then an optional `.`.
    Isg {
        /// Whether `.` was typed.
        dot: bool,
    },
}

/// The digits of a program line typed so far after `GTO CHS`: none, one or two.
///
/// It is the operand of [`Pending::GotoLine`]. The third digit completes the line, so a
/// partial line never holds three. The count is checked when a `PartialLine` is made.
/// Two values are equal when they hold the same digits in the same order.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Digit, PartialLine, Pending};
///
/// let mut calc = Calculator::new();
/// calc.press_keys("GTO CHS 1 2")?;
/// let typed = PartialLine::new(&[Digit::D1, Digit::D2]);
/// assert_eq!(calc.pending(), typed.map(Pending::GotoLine));
/// assert_eq!(typed.as_ref().map(PartialLine::digits), Some(&[Digit::D1, Digit::D2][..]));
/// assert_eq!(PartialLine::new(&[Digit::D1; 3]), None);
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PartialLine {
    /// The typed digits first, then `D0` in the unused places, so that derived equality
    /// and hashing compare the typed digits only.
    digits: [Digit; 2],
    /// How many of `digits` were typed, 0 to 2.
    len: u8,
}

impl fmt::Debug for PartialLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PartialLine").field(&self.digits()).finish()
    }
}

impl PartialLine {
    /// The partial line with no digits typed.
    pub(crate) const EMPTY: PartialLine = PartialLine {
        digits: [Digit::D0; 2],
        len: 0,
    };

    /// Returns the partial line made of `digits`, or `None` if there are more than two.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, PartialLine};
    ///
    /// assert!(PartialLine::new(&[]).is_some());
    /// assert!(PartialLine::new(&[Digit::D9, Digit::D9]).is_some());
    /// assert!(PartialLine::new(&[Digit::D9, Digit::D9, Digit::D9]).is_none());
    /// ```
    pub fn new(digits: &[Digit]) -> Option<PartialLine> {
        let mut line = PartialLine::EMPTY;
        if digits.len() > line.digits.len() {
            return None;
        }
        for (slot, digit) in line.digits.iter_mut().zip(digits) {
            *slot = *digit;
        }
        line.len = u8::try_from(digits.len()).ok()?;
        Some(line)
    }

    /// Returns the digits typed so far, in the order they were typed.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, PartialLine};
    ///
    /// let line = PartialLine::new(&[Digit::D4, Digit::D0]);
    /// assert_eq!(line.as_ref().map(PartialLine::digits), Some(&[Digit::D4, Digit::D0][..]));
    /// ```
    pub fn digits(&self) -> &[Digit] {
        self.digits.get(..usize::from(self.len)).unwrap_or_default()
    }

    /// Returns the partial line whose `count` typed digits make `value`, with leading
    /// zeros, or `None` if `count` is above 2 or `value` needs more than `count` digits.
    pub(crate) fn from_number(count: u8, value: u16) -> Option<PartialLine> {
        let mut digits = Vec::new();
        let mut rest = value;
        for _ in 0..count {
            digits.push(Digit::new(u8::try_from(rest % 10).ok()?)?);
            rest /= 10;
        }
        if rest != 0 {
            return None;
        }
        digits.reverse();
        PartialLine::new(&digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash(line: &PartialLine) -> u64 {
        let mut hasher = DefaultHasher::new();
        line.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn equal_typed_digits_are_equal_and_hash_equal() {
        let a = PartialLine::new(&[Digit::D1]).unwrap();
        let b = PartialLine::from_number(1, 1).unwrap();
        assert_eq!(a, b);
        assert_eq!(hash(&a), hash(&b));
        assert_ne!(a, PartialLine::new(&[Digit::D1, Digit::D0]).unwrap());
        assert_ne!(a, PartialLine::new(&[Digit::D1, Digit::D1]).unwrap());
        assert_eq!(
            hash(&PartialLine::EMPTY),
            hash(&PartialLine::new(&[]).unwrap())
        );
    }

    #[test]
    fn from_number_pads_and_refuses_what_does_not_fit() {
        let two = PartialLine::from_number(2, 5).unwrap();
        assert_eq!(two.digits(), [Digit::D0, Digit::D5]);
        assert_eq!(PartialLine::from_number(0, 0), Some(PartialLine::EMPTY));
        assert_eq!(PartialLine::from_number(0, 7), None);
        assert_eq!(PartialLine::from_number(1, 50), None);
        assert_eq!(PartialLine::from_number(2, 100), None);
        assert_eq!(PartialLine::from_number(3, 0), None);
        assert_eq!(PartialLine::from_number(3, 123), None);
    }

    #[test]
    fn debug_lists_the_typed_digits_only() {
        let line = PartialLine::new(&[Digit::D1]).unwrap();
        assert_eq!(format!("{line:?}"), "PartialLine([Digit(1)])");
    }
}
