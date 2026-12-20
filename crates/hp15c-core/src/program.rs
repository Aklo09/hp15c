//! Program memory: the stored instruction lines and the current line.

use crate::error::Error;
use crate::op::{Label, Op};

/// Bytes held by one register of the common pool.
pub const BYTES_PER_REGISTER: usize = 7;

/// The most bytes the program can hold: 64 registers of 7 bytes.
#[cfg(feature = "serde")]
pub const MAX_BYTES: usize = 64 * BYTES_PER_REGISTER;

/// Program memory: lines 001 to n, and the current line.
///
/// Line 000 is the top of memory and holds no instruction. The current line is the one
/// last shown or stepped to; a new line goes after it. [`Program`] does not know the
/// size of the shared register pool, so inserting never fails here. The caller checks
/// that the line fits with [`Program::registers_with`] before it inserts.
///
/// With the `serde` feature, deserializing fails if the current line is past the last
/// line, a line is not a valid programmable instruction, or the lines take more than
/// 448 bytes (64 registers of 7 bytes).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "ProgramRepr"))]
pub(crate) struct Program {
    lines: Vec<Op>,
    current: usize,
}

/// The shape of [`Program`] before it is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct ProgramRepr {
    lines: Vec<Op>,
    current: usize,
}

#[cfg(feature = "serde")]
impl TryFrom<ProgramRepr> for Program {
    type Error = String;

    fn try_from(v: ProgramRepr) -> Result<Self, String> {
        if v.current > v.lines.len() {
            return Err(format!(
                "current line {} is past the last line {}",
                v.current,
                v.lines.len()
            ));
        }
        if let Some(op) = v.lines.iter().find(|op| !op.is_programmable()) {
            return Err(format!("{op:?} is not a valid program line"));
        }
        let program = Program {
            lines: v.lines,
            current: v.current,
        };
        if program.bytes() > MAX_BYTES {
            return Err(format!("{} program bytes", program.bytes()));
        }
        Ok(program)
    }
}

impl Program {
    /// Creates an empty program at line 000.
    #[cfg(test)]
    pub fn new() -> Program {
        Program::default()
    }

    /// Returns the number of lines, not counting line 000.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Returns `true` if there are no lines.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Returns the current line number, from 0 (line 000) to [`Program::len`].
    pub fn current(&self) -> usize {
        self.current
    }

    /// Returns the instruction on line `n`, counting from 1.
    ///
    /// Returns `None` for line 000 and for lines past the end.
    pub fn line(&self, n: usize) -> Option<Op> {
        self.lines.get(n.checked_sub(1)?).copied()
    }

    /// Returns the instruction on the current line, or `None` at line 000.
    pub fn current_op(&self) -> Option<Op> {
        self.line(self.current)
    }

    /// Returns all lines in order, starting with line 001.
    pub fn lines(&self) -> &[Op] {
        &self.lines
    }

    /// Returns the program memory the lines take, in bytes.
    pub fn bytes(&self) -> usize {
        self.lines.iter().map(|op| usize::from(op.bytes())).sum()
    }

    /// Returns the pool registers the program takes, pp: the bytes divided by 7, rounded
    /// up.
    pub fn registers(&self) -> usize {
        self.registers_with(0)
    }

    /// Returns the pool registers the program would take with `extra` more bytes.
    pub fn registers_with(&self, extra: usize) -> usize {
        (self.bytes() + extra).div_ceil(BYTES_PER_REGISTER)
    }

    /// Inserts `op` after the current line and makes it the current line.
    ///
    /// Later lines move down. Memory limits are not checked here.
    pub fn insert(&mut self, op: Op) {
        self.lines.insert(self.current, op);
        self.current += 1;
    }

    /// Deletes the current line and moves to the line before it.
    ///
    /// Does nothing at line 000.
    pub fn delete(&mut self) {
        if self.current > 0 {
            self.lines.remove(self.current - 1);
            self.current -= 1;
        }
    }

    /// Replaces every line with `lines` and moves to line 000.
    ///
    /// Memory limits are not checked here.
    pub(crate) fn replace_lines(&mut self, lines: Vec<Op>) {
        self.lines = lines;
        self.current = 0;
    }

    /// Moves forward one line; from the last line this wraps to line 000.
    pub fn step_forward(&mut self) {
        self.current = if self.current >= self.lines.len() {
            0
        } else {
            self.current + 1
        };
    }

    /// Moves back one line; from line 000 this wraps to the last line (staying at 000
    /// if there are no lines).
    pub fn step_back(&mut self) {
        self.current = match self.current {
            0 => self.lines.len(),
            n => n - 1,
        };
    }

    /// Moves to line `n`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperLine`] if `n` is above the number of lines.
    pub fn go_to(&mut self, n: usize) -> Result<(), Error> {
        if n > self.lines.len() {
            return Err(Error::ImproperLine);
        }
        self.current = n;
        Ok(())
    }

    /// Returns the line of the first `LBL label`, searching forward from the line after
    /// `from`, wrapping through line 000 and ending with line `from` itself.
    ///
    /// Duplicate labels are allowed; the first one met wins. Returns `None` if no line
    /// carries the label.
    pub fn find_label(&self, label: Label, from: usize) -> Option<usize> {
        let from = from.min(self.lines.len());
        let target = Some(Op::Label(label));
        (from + 1..=self.lines.len())
            .chain(1..=from)
            .find(|&n| self.line(n) == target)
    }

    /// Moves to line 000, keeping the lines.
    pub fn rewind(&mut self) {
        self.current = 0;
    }

    /// Removes every line and moves to line 000.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.current = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;
    use crate::op::{ArithOp, FormatArg, FormatKind, Label};

    fn digit(d: u8) -> Op {
        Op::Digit(Digit::new(d).unwrap())
    }

    fn program(digits: &[u8]) -> Program {
        let mut p = Program::new();
        for &d in digits {
            p.insert(digit(d));
        }
        p
    }

    #[test]
    fn insert_goes_after_current_line() {
        let mut p = program(&[1, 2, 3]);
        assert_eq!(p.current(), 3);
        p.go_to(1).unwrap();
        p.insert(digit(9));
        assert_eq!(p.current(), 2);
        assert_eq!(p.lines(), [digit(1), digit(9), digit(2), digit(3)]);
        assert_eq!(p.line(2), Some(digit(9)));
        assert_eq!(p.line(0), None);
        assert_eq!(p.line(5), None);
    }

    #[test]
    fn delete_moves_to_previous_line() {
        let mut p = program(&[1, 2, 3]);
        p.go_to(2).unwrap();
        p.delete();
        assert_eq!(p.lines(), [digit(1), digit(3)]);
        assert_eq!(p.current(), 1);
        p.delete();
        assert_eq!(p.current(), 0);
        p.delete();
        assert_eq!(p.lines(), [digit(3)]);
        assert_eq!(p.current(), 0);
    }

    #[test]
    fn stepping_wraps() {
        let mut p = program(&[1, 2]);
        p.step_forward();
        assert_eq!(p.current(), 0);
        p.step_forward();
        assert_eq!(p.current(), 1);
        p.step_back();
        p.step_back();
        assert_eq!(p.current(), 2);
        let mut empty = Program::new();
        empty.step_back();
        empty.step_forward();
        assert_eq!(empty.current(), 0);
    }

    #[test]
    fn go_to_checks_range() {
        let mut p = program(&[1, 2]);
        assert_eq!(p.go_to(3), Err(Error::ImproperLine));
        assert_eq!(p.current(), 2);
        assert_eq!(p.go_to(0), Ok(()));
        assert_eq!(Program::new().go_to(1), Err(Error::ImproperLine));
    }

    #[test]
    fn find_label_searches_forward_and_wraps() {
        let a = Label::A;
        let one = Label::numbered(Digit::D1);
        let mut p = Program::new();
        assert_eq!(p.find_label(a, 0), None);
        for op in [
            Op::Label(a),
            digit(1),
            Op::Label(one),
            digit(2),
            Op::Label(a),
        ] {
            p.insert(op);
        }
        // From line 000 the first match wins; from line 1 the search moves on to line 5.
        assert_eq!(p.find_label(a, 0), Some(1));
        assert_eq!(p.find_label(a, 1), Some(5));
        // From line 5 it wraps through 000 and finds line 1; label 1 is found from anywhere.
        assert_eq!(p.find_label(a, 5), Some(1));
        assert_eq!(p.find_label(one, 3), Some(3));
        assert_eq!(p.find_label(Label::numbered(Digit::D9), 2), None);
        // A start beyond the end behaves like the last line.
        assert_eq!(p.find_label(one, 99), Some(3));
    }

    #[test]
    fn rewind_and_clear() {
        let mut p = program(&[1, 2]);
        p.rewind();
        assert_eq!((p.len(), p.current()), (2, 0));
        p.go_to(1).unwrap();
        p.clear();
        assert_eq!((p.len(), p.current()), (0, 0));
        assert!(p.is_empty());
    }

    #[test]
    fn size_counts_bytes_and_registers() {
        let mut p = Program::new();
        assert_eq!((p.bytes(), p.registers()), (0, 0));
        p.insert(digit(1));
        assert_eq!((p.bytes(), p.registers()), (1, 1));
        for _ in 0..6 {
            p.insert(digit(1));
        }
        assert_eq!((p.bytes(), p.registers()), (7, 1));
        assert_eq!(p.registers_with(1), 2);
        p.insert(Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2)));
        assert_eq!((p.bytes(), p.registers()), (9, 2));
        p.insert(Op::Label(Label::from_index(0).unwrap()));
        p.insert(Op::Arith(ArithOp::Add));
        assert_eq!(p.bytes(), 11);
        assert_eq!(Op::Format(FormatKind::Fix, FormatArg::Indirect).bytes(), 2);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_bad_state() {
        let p = program(&[1, 2]);
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Program>(&json).unwrap(), p);
        let parse = |lines: &str, current: usize| {
            serde_json::from_str::<Program>(&format!("{{\"lines\":{lines},\"current\":{current}}}"))
        };
        assert!(parse("[{\"Digit\":1}]", 1).is_ok());
        // The current line is past the last line.
        assert!(parse("[{\"Digit\":1}]", 2).is_err());
        // Not programmable.
        assert!(parse("[\"Backspace\"]", 0).is_err());
        assert!(parse("[{\"GotoLine\":5}]", 0).is_err());
        // Field out of range.
        assert!(parse("[{\"Digit\":12}]", 0).is_err());
        assert!(parse("[{\"Format\":[\"Fix\",{\"Number\":10}]}]", 0).is_err());
        // 449 one-byte lines.
        let many = |n: usize| format!("[{}]", vec!["{\"Digit\":1}"; n].join(","));
        assert!(parse(&many(448), 0).is_ok());
        assert!(parse(&many(449), 0).is_err());
    }
}
