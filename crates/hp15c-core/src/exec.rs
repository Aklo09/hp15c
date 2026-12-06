//! Running programs: the run state, the return stack and the executor behind
//! [`Calculator::step`].
//!
//! The program position ([`Program::current`](crate::Program::current)) is the line that
//! runs next, except that line 000 holds nothing and runs line 001. A line that runs
//! without branching moves the position to the next line, and moving past the last line
//! acts as `RTN`.

use crate::Calculator;
use crate::error::Error;
use crate::matrix::Value;
use crate::op::{Label, Op, Target};

/// Whether a program is running.
///
/// See [`Calculator::step`] for how a caller drives a program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RunState {
    /// No program is running: it halted, or none was started.
    #[default]
    Stopped,
    /// A program is running and has more lines to execute.
    Running,
    /// A `PSE` line just ran. The next [`Calculator::step`] continues the program.
    Paused,
}

/// The most subroutine calls that can be pending at once.
pub(crate) const MAX_RETURNS: usize = 7;

/// The lines that pending `GSB`s return to, innermost last. At most [`MAX_RETURNS`].
///
/// A return line is the line after its `GSB`, so it can be one past the last line; running
/// it acts as another `RTN`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "ReturnStackRepr"))]
pub(crate) struct ReturnStack(Vec<usize>);

/// The shape of [`ReturnStack`] before its depth is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct ReturnStackRepr(Vec<usize>);

#[cfg(feature = "serde")]
impl TryFrom<ReturnStackRepr> for ReturnStack {
    type Error = String;

    fn try_from(v: ReturnStackRepr) -> Result<Self, String> {
        if v.0.len() > MAX_RETURNS {
            return Err(format!(
                "{} pending returns, at most {MAX_RETURNS}",
                v.0.len()
            ));
        }
        Ok(ReturnStack(v.0))
    }
}

impl ReturnStack {
    /// The pending return lines, outermost first.
    #[cfg(feature = "serde")]
    pub(crate) fn lines(&self) -> &[usize] {
        &self.0
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    fn is_full(&self) -> bool {
        self.0.len() >= MAX_RETURNS
    }

    fn push(&mut self, line: usize) {
        self.0.push(line);
    }

    fn pop(&mut self) -> Option<usize> {
        self.0.pop()
    }
}

/// What a line that ran successfully does to the program position.
#[derive(Clone, Copy, Debug)]
enum Flow {
    /// Continue with the next line.
    Next,
    /// Skip the next line.
    Skip,
    /// `GTO`: continue at this line.
    Jump(usize),
    /// `GSB`: continue at `to` and remember `ret`.
    Call { to: usize, ret: usize },
    /// `RTN`.
    Return,
    /// `R/S`: stop.
    Halt,
    /// `PSE`: continue with the next line after a pause.
    Pause,
}

impl Calculator {
    /// Whether a program is running, paused or stopped.
    pub fn run_state(&self) -> RunState {
        self.run
    }

    /// Runs the program for at most `max_ops` lines and returns the new state.
    ///
    /// Start a program from the keyboard with `R/S` (from the current line) or `GSB` and a
    /// label (including `f A` to `f E`), then call `step` until it returns
    /// [`RunState::Stopped`]:
    ///
    /// - [`RunState::Running`]: the program has more lines; call `step` again. The
    ///   display shows `running`.
    /// - [`RunState::Paused`]: a `PSE` line just ran. Show the display (X) for about a
    ///   second, then call `step` again.
    /// - [`RunState::Stopped`]: the program ended at `R/S`, at an `RTN` with nothing to
    ///   return to, or at an error, which the display shows. Also returned when no
    ///   program was running.
    ///
    /// Each line runs like the same key pressed on the keyboard. Pressing a key on the
    /// calculator while the program runs or is paused stops it. Bounding `max_ops` keeps
    /// an endless loop from hanging the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RunState};
    ///
    /// let mut calc = Calculator::new();
    /// // LBL A, 2, ×, RTN: doubles X.
    /// calc.press_keys("g R/S f SST sqrt 2 * g GSB g R/S").unwrap();
    /// calc.press_keys("5 f sqrt").unwrap(); // f A
    /// assert_eq!(calc.run_state(), RunState::Running);
    /// assert_eq!(calc.display().text, "running");
    /// let mut state = calc.step(2);
    /// while state != RunState::Stopped {
    ///     state = calc.step(100);
    /// }
    /// assert_eq!(calc.display().text, "10.0000");
    /// ```
    pub fn step(&mut self, max_ops: usize) -> RunState {
        if max_ops == 0 {
            return self.run;
        }
        if self.run == RunState::Paused {
            self.run = RunState::Running;
            if std::mem::take(&mut self.end_after_pause) {
                self.return_or_stop();
            }
        }
        for _ in 0..max_ops {
            if self.run != RunState::Running {
                break;
            }
            self.run_line();
        }
        self.run
    }

    /// Stops the program and ends any number still being keyed in.
    pub(crate) fn stop(&mut self) {
        self.run = RunState::Stopped;
        self.end_after_pause = false;
        self.end_entry();
    }

    /// Executes an op from the keyboard when no program is running.
    ///
    /// In Run mode this is where `GTO`, `GSB`, `RTN`, `R/S` and `SST` take effect; every
    /// other op is just [`Calculator::execute`]d.
    pub(crate) fn press_op(&mut self, op: Op) -> Result<(), Error> {
        if self.program_mode {
            return self.execute(op).map(drop);
        }
        match op {
            Op::Gto(target) | Op::Gsb(target) => {
                self.end_entry();
                let to = self.resolve_target(target, self.program.current())?;
                self.execute(op)?;
                self.program.go_to(to)?;
                if matches!(op, Op::Gsb(_)) {
                    self.returns.clear();
                    self.run = RunState::Running;
                }
            }
            Op::Rtn => {
                self.execute(op)?;
                self.returns.clear();
                self.program.rewind();
            }
            Op::RunStop => {
                self.execute(op)?;
                self.run = RunState::Running;
            }
            Op::SingleStep => {
                self.execute(op)?;
                self.run = RunState::Running;
                self.run_line();
                if std::mem::take(&mut self.end_after_pause) {
                    self.return_or_stop();
                }
                if self.run != RunState::Stopped {
                    self.stop();
                }
            }
            _ => {
                self.execute(op)?;
            }
        }
        Ok(())
    }

    /// Runs the line at the program position and moves the position. An error stops the
    /// program with the position on the failing line.
    fn run_line(&mut self) {
        let line = self.program.current().max(1);
        let Some(op) = self.program.line(line) else {
            self.return_or_stop();
            return;
        };
        match self.exec_line(op, line) {
            Err(e) => {
                self.set_line(line);
                self.error = Some(e);
                self.stop();
            }
            Ok(Flow::Next) => self.advance(line + 1),
            Ok(Flow::Skip) => self.advance(line + 2),
            Ok(Flow::Jump(to)) => self.set_line(to),
            Ok(Flow::Call { to, ret }) => {
                self.returns.push(ret);
                self.set_line(to);
            }
            Ok(Flow::Return) => self.return_or_stop(),
            Ok(Flow::Halt) => {
                self.advance_or_rewind(line + 1);
                self.stop();
            }
            Ok(Flow::Pause) => {
                if line + 1 > self.program.len() {
                    // Pause first; the next `step` runs the automatic RTN.
                    self.set_line(line);
                    self.end_after_pause = true;
                } else {
                    self.set_line(line + 1);
                }
                if self.run == RunState::Running {
                    self.run = RunState::Paused;
                }
            }
        }
    }

    /// Executes one program line and says where the program goes next. Nothing changes
    /// if a branch target is missing or the return stack is full.
    fn exec_line(&mut self, op: Op, line: usize) -> Result<Flow, Error> {
        let to = match op {
            Op::Gto(target) | Op::Gsb(target) => Some(self.resolve_target(target, line)?),
            _ => None,
        };
        if matches!(op, Op::Gsb(_)) && self.returns.is_full() {
            return Err(Error::SubroutineTooDeep);
        }
        let skip = self.execute(op)?;
        Ok(match (op, to) {
            (Op::Gto(_), Some(to)) => Flow::Jump(to),
            (Op::Gsb(_), Some(to)) => Flow::Call { to, ret: line + 1 },
            (Op::Rtn, _) => Flow::Return,
            (Op::RunStop, _) => Flow::Halt,
            (Op::Pause, _) => Flow::Pause,
            _ if skip => Flow::Skip,
            _ => Flow::Next,
        })
    }

    /// The line a `GTO` or `GSB` at line `from` goes to. `I` holding a matrix descriptor
    /// goes to the label of the matrix's letter, A to E.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::ImproperLine`] if the label is not in the program, if I holds a
    /// label index above 24, or if I is negative and names a line past the last one.
    fn resolve_target(&self, target: Target, from: usize) -> Result<usize, Error> {
        let label = match target {
            Target::Label(label) => label,
            // The letter of a descriptor in I names the label; nothing else of the matrix
            // counts (Owner's Handbook p. 174).
            Target::Indirect => match self.memory.index_value() {
                Value::Matrix(name) => u8::try_from(name.index())
                    .ok()
                    .and_then(Label::letter)
                    .ok_or(Error::ImproperLine)?,
                Value::Number(_) => {
                    let index = self.index_magnitude()?;
                    if self.memory.index_register().is_negative() {
                        return usize::try_from(index)
                            .ok()
                            .filter(|&line| line <= self.program.len())
                            .ok_or(Error::ImproperLine);
                    }
                    u8::try_from(index)
                        .ok()
                        .and_then(Label::from_index)
                        .ok_or(Error::ImproperLine)?
                }
            },
        };
        self.program
            .find_label(label, from)
            .ok_or(Error::ImproperLine)
    }

    /// Moves to `line`; running past the last line acts as `RTN`.
    fn advance(&mut self, line: usize) {
        if line > self.program.len() {
            self.return_or_stop();
        } else {
            self.set_line(line);
        }
    }

    /// Moves to `line`, or to line 000 if there is no such line.
    fn advance_or_rewind(&mut self, line: usize) {
        self.set_line(if line > self.program.len() { 0 } else { line });
    }

    /// `RTN`: continues at the last pending return line, or stops at line 000 if there is
    /// none. A return line past the last line returns again.
    fn return_or_stop(&mut self) {
        self.end_entry();
        loop {
            match self.returns.pop() {
                Some(line) if line <= self.program.len() => {
                    self.set_line(line);
                    return;
                }
                Some(_) => {}
                None => {
                    self.set_line(0);
                    self.stop();
                    return;
                }
            }
        }
    }

    /// Sets the program position. Every caller passes a line that exists, so the error
    /// arm only guards against a bug.
    fn set_line(&mut self, line: usize) {
        if let Err(e) = self.program.go_to(line) {
            self.error = Some(e);
            self.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Key;

    fn with_program(keys: &str) -> Calculator {
        let mut c = Calculator::new();
        c.press_keys("g R/S").unwrap();
        c.press_keys(keys).unwrap();
        c.press_keys("g R/S f RDN").unwrap();
        c
    }

    #[test]
    fn step_without_a_program_does_nothing() {
        let mut c = Calculator::new();
        assert_eq!(c.run_state(), RunState::Stopped);
        assert_eq!(c.step(10), RunState::Stopped);
        assert_eq!(c.step(0), RunState::Stopped);
        // R/S on an empty program starts, and the first line is the automatic RTN.
        c.press_keys("R/S").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
        assert_eq!(c.step(0), RunState::Running);
        assert_eq!(c.step(1), RunState::Stopped);
        assert_eq!(c.current_line(), 0);
    }

    #[test]
    fn endless_loop_is_bounded_by_max_ops() {
        let mut c = with_program("f SST 1 GTO 1");
        c.press_keys("GSB 1").unwrap();
        for _ in 0..5 {
            assert_eq!(c.step(1_000), RunState::Running);
        }
        // One line at a time: LBL 1, GTO 1, LBL 1, ...
        c.step(1);
        assert_eq!(c.current_line(), 2);
        c.step(1);
        assert_eq!(c.current_line(), 1);
    }

    #[test]
    fn gsb_on_the_last_line_nests_until_error_5() {
        let mut c = with_program("f SST 1 GSB 1");
        c.press_keys("GSB 1").unwrap();
        // The GSB on the last line pushes a return line past the end; it never returns.
        while c.step(100) != RunState::Stopped {
            if c.display().text == "Error 5" {
                break;
            }
        }
        assert_eq!(c.display().text, "Error 5");
    }

    #[test]
    fn no_panic_on_any_key_sequence() {
        // A fixed pseudo-random walk over every key, running programs in between.
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..40 {
            let mut c = Calculator::new();
            for _ in 0..600 {
                let n = usize::try_from(next() % 39).unwrap();
                c.press(Key::ALL[n]);
                if next() % 4 == 0 {
                    c.step(usize::try_from(next() % 50).unwrap());
                }
                let _ = c.display();
            }
            c.step(10_000);
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_bad_run_state() {
        // LBL 1, GSB 1: three GSBs pending after the first few lines.
        let mut c = with_program("f SST 1 GSB 1");
        c.press_keys("GSB 1").unwrap();
        c.step(7);
        assert_eq!(c.run_state(), RunState::Running);
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok());
        let returns = "\"returns\":[3,3,3]";
        assert!(json.contains(returns), "{json}");
        let with = |new: &str| json.replace(returns, &format!("\"returns\":{new}"));
        // Seven pending returns are fine, eight are not.
        assert!(serde_json::from_str::<Calculator>(&with("[3,3,3,3,3,3,3]")).is_ok());
        assert!(serde_json::from_str::<Calculator>(&with("[3,3,3,3,3,3,3,3]")).is_err());
        // A return line must be in 1..=lines + 1; the program has 2 lines.
        assert!(serde_json::from_str::<Calculator>(&with("[3]")).is_ok());
        assert!(serde_json::from_str::<Calculator>(&with("[4]")).is_err());
        assert!(serde_json::from_str::<Calculator>(&with("[0]")).is_err());
        // A running program needs Run mode and no error.
        let in_pr = json.replace("\"program_mode\":false", "\"program_mode\":true");
        assert_ne!(in_pr, json);
        assert!(serde_json::from_str::<Calculator>(&in_pr).is_err());
        // The end-after-pause marker only makes sense while paused.
        let marked = json.replace("\"end_after_pause\":false", "\"end_after_pause\":true");
        assert_ne!(marked, json);
        assert!(serde_json::from_str::<Calculator>(&marked).is_err());
        let unknown = json.replace("\"run\":\"Running\"", "\"run\":\"Flying\"");
        assert_ne!(unknown, json);
        assert!(serde_json::from_str::<Calculator>(&unknown).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn user_mode_round_trips() {
        let mut c = Calculator::new();
        c.press_keys("f RCL").unwrap();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert!(back.display().annunciators.user);
    }
}
