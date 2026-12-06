//! Running programs: the run state, the return stack and the executor behind
//! [`Calculator::step`].
//!
//! The program position ([`Program::current`](crate::Program::current)) is the line that
//! runs next, except that line 000 holds nothing and runs line 001. A line that runs
//! without branching moves the position to the next line, and moving past the last line
//! acts as `RTN`.
//!
//! SOLVE runs the user's function through the same executor: each evaluation pushes a
//! [`Return::Solver`] marker and branches to the label, and the `RTN` that pops the marker
//! hands f(x) to the solver instead of returning to a line.

use crate::Calculator;
use crate::error::Error;
use crate::math::solve::{Solver, Step};
use crate::matrix::Value;
use crate::memory;
use crate::number::Real;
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

/// Where a pending return goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) enum Return {
    /// Back to this line, the line after a `GSB` (or after a SOLVE run as a program line).
    /// It can be one past the last line; running it acts as another `RTN`.
    Line(usize),
    /// Back to the solver of the SOLVE in progress, which takes f(x) from X. A marker is
    /// pushed for every evaluation of the function, so it counts as a pending return, and
    /// there is at most one (SOLVE cannot be nested).
    Solver,
}

/// The pending returns, innermost last. At most [`MAX_RETURNS`].
///
/// While a SOLVE runs as a program line, the entry under its [`Return::Solver`] marker is
/// the [`Return::Line`] for the line after the SOLVE.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "ReturnStackRepr"))]
pub(crate) struct ReturnStack(Vec<Return>);

/// The shape of [`ReturnStack`] before its depth is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct ReturnStackRepr(Vec<Return>);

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
    /// The pending returns, outermost first.
    #[cfg(any(test, feature = "serde"))]
    pub(crate) fn entries(&self) -> &[Return] {
        &self.0
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_full(&self) -> bool {
        self.0.len() >= MAX_RETURNS
    }

    fn push(&mut self, entry: Return) {
        self.0.push(entry);
    }

    fn pop(&mut self) -> Option<Return> {
        self.0.pop()
    }

    /// Drops the entries a SOLVE added: everything from its marker up, and the return
    /// line under the marker if the SOLVE ran as a program line.
    fn drop_solver(&mut self, in_program: bool) {
        if let Some(at) = self.0.iter().rposition(|r| *r == Return::Solver) {
            self.0.truncate(at);
            if in_program && matches!(self.0.last(), Some(Return::Line(_))) {
                self.0.pop();
            }
        }
    }
}

/// A SOLVE in progress: the search, where the function starts and what the SOLVE needs
/// to finish.
///
/// It exists exactly while a [`Return::Solver`] marker is on the return stack.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct SolverRun {
    search: Solver,
    /// The line of the function's label.
    pub(crate) entry: usize,
    /// Whether the SOLVE was run as a program line, which pushed a return line under the
    /// first marker.
    pub(crate) in_program: bool,
    /// What the last run of the function left in Y, which ends up in T.
    last_y: Value,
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
    /// `SOLVE` started: the position is already at the function.
    Started,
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
                    self.clear_returns();
                    self.run = RunState::Running;
                }
            }
            Op::Solve(label) => {
                self.end_entry();
                self.start_solve(label, None)?;
                self.run = RunState::Running;
            }
            Op::Rtn => {
                self.execute(op)?;
                self.clear_returns();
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
                self.abandon_solve();
                self.stop();
            }
            Ok(Flow::Next) => self.advance(line + 1),
            Ok(Flow::Skip) => self.advance(line + 2),
            Ok(Flow::Jump(to)) => self.set_line(to),
            Ok(Flow::Call { to, ret }) => {
                self.returns.push(Return::Line(ret));
                self.set_line(to);
            }
            Ok(Flow::Started) => {}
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
        if let Op::Solve(label) = op {
            self.end_entry();
            self.start_solve(label, Some(line))?;
            return Ok(Flow::Started);
        }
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
    /// none. A return line past the last line returns again. A solver marker hands f(x)
    /// to the solver (see [`Calculator::solver_returned`]).
    fn return_or_stop(&mut self) {
        self.end_entry();
        loop {
            match self.returns.pop() {
                Some(Return::Line(line)) if line <= self.program.len() => {
                    self.set_line(line);
                    return;
                }
                Some(Return::Line(_)) => {}
                Some(Return::Solver) => {
                    self.solver_returned();
                    return;
                }
                None => {
                    self.set_line(0);
                    self.stop();
                    return;
                }
            }
        }
    }

    /// Empties the return stack and drops the SOLVE in progress, if any: no marker is left
    /// for it to return to. Every operation that clears the pending returns (RTN, GSB and
    /// CLEAR PRGM from the keyboard, GTO CHS nnn, an edit or a load of the program) goes
    /// through here.
    pub(crate) fn clear_returns(&mut self) {
        self.returns.clear();
        self.solver = None;
    }

    /// The pool registers a SOLVE in progress holds. See [`memory::iteration_registers`].
    pub(crate) fn iteration_registers(&self) -> usize {
        memory::iteration_registers(self.solver.is_some())
    }

    /// Starts SOLVE with the function at `label`, from the estimates in Y and X: from the
    /// program line `line`, or from the keyboard if `line` is `None`. The position moves
    /// to the function and the first run of it is set up.
    ///
    /// Run as a program line, SOLVE keeps a return to the line after it on the return
    /// stack; every run of the function then needs one more entry. From the keyboard it
    /// keeps none (Owner's Handbook p. 192) and, like a keyboard GSB, first clears the
    /// return stack and drops any SOLVE halted earlier.
    ///
    /// # Errors
    ///
    /// In this order: [`Error::RecursiveSolve`] when a program line meets a SOLVE in
    /// progress, [`Error::ImproperLine`] if the label is not in the program,
    /// [`Error::SubroutineTooDeep`] if the return stack has no room (program line only),
    /// [`Error::InsufficientMemory`] if 5 pool registers are not free, and
    /// [`Error::ImproperMatrixOperation`] for a descriptor in X or Y. Nothing changes.
    fn start_solve(&mut self, label: Label, line: Option<usize>) -> Result<(), Error> {
        if line.is_some() && self.solver.is_some() {
            return Err(Error::RecursiveSolve);
        }
        let from = line.unwrap_or_else(|| self.program.current());
        let entry = self
            .program
            .find_label(label, from)
            .ok_or(Error::ImproperLine)?;
        if line.is_some() && self.returns.len() + 2 > MAX_RETURNS {
            return Err(Error::SubroutineTooDeep);
        }
        let (dd, pp) = (self.memory.highest(), self.program.registers());
        let with_solver = memory::iteration_registers(true);
        if memory::uncommitted_registers(
            dd,
            pp,
            self.flags.complex(),
            self.matrices.count(),
            with_solver,
        )
        .is_none()
        {
            return Err(Error::InsufficientMemory);
        }
        let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
        let search = Solver::new(y, x);
        let first = search.pending();
        if let Some(line) = line {
            self.returns.push(Return::Line(line + 1));
        } else {
            self.clear_returns();
        }
        self.solver = Some(SolverRun {
            search,
            entry,
            in_program: line.is_some(),
            last_y: Value::Number(Real::ZERO),
        });
        self.begin_evaluation(first, entry);
        Ok(())
    }

    /// Sets up one run of the user's function at `x`: x in X, Y, Z and T, stack lift
    /// enabled so that the function's first number lifts it (p. 181), a marker to return
    /// to the solver, and the position at the function's label.
    fn begin_evaluation(&mut self, x: Real, entry: usize) {
        self.stack.fill_real(x);
        self.stack.set_lift(true);
        self.stack.set_clear_imaginary(true);
        self.returns.push(Return::Solver);
        self.set_line(entry);
    }

    /// The function returned: gives f(x), the real part of X, to the solver, which either
    /// sets up the next run or finishes. A descriptor in X is Error 1, which stops the
    /// program and abandons the SOLVE.
    fn solver_returned(&mut self) {
        let Some(mut run) = self.solver.take() else {
            self.set_line(0);
            self.stop();
            return;
        };
        run.last_y = self.stack.y_value();
        let f = match self.stack.number_x() {
            Ok(f) => f,
            Err(e) => {
                if run.in_program {
                    self.returns.pop();
                }
                self.error = Some(e);
                self.stop();
                return;
            }
        };
        match run.search.feed(f) {
            Step::Evaluate(x) => {
                let entry = run.entry;
                self.solver = Some(run);
                self.begin_evaluation(x, entry);
            }
            Step::Done(solution) => {
                self.stack
                    .set_real_stack(solution.x, solution.previous, solution.f, run.last_y);
                self.stack.set_lift(true);
                self.stack.set_clear_imaginary(true);
                if run.in_program {
                    match self.returns.pop() {
                        // A root continues at the next line, no root skips it (p. 192).
                        Some(Return::Line(ret)) => {
                            self.advance(if solution.root { ret } else { ret + 1 })
                        }
                        _ => {
                            self.set_line(0);
                            self.stop();
                        }
                    }
                } else {
                    self.set_line(0);
                    if !solution.root {
                        self.error = Some(Error::NoRoot);
                    }
                    self.stop();
                }
            }
        }
    }

    /// Drops the SOLVE in progress and the returns it added, after an error in the
    /// function stopped the program.
    fn abandon_solve(&mut self) {
        if let Some(run) = self.solver.take() {
            self.returns.drop_solver(run.in_program);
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
        let returns = "\"returns\":[{\"Line\":3},{\"Line\":3},{\"Line\":3}]";
        assert!(json.contains(returns), "{json}");
        let lines = |v: &[usize]| {
            let each: Vec<String> = v.iter().map(|l| format!("{{\"Line\":{l}}}")).collect();
            json.replace(returns, &format!("\"returns\":[{}]", each.join(",")))
        };
        // Seven pending returns are fine, eight are not.
        assert!(serde_json::from_str::<Calculator>(&lines(&[3; 7])).is_ok());
        assert!(serde_json::from_str::<Calculator>(&lines(&[3; 8])).is_err());
        // A return line must be in 1..=lines + 1; the program has 2 lines.
        assert!(serde_json::from_str::<Calculator>(&lines(&[3])).is_ok());
        assert!(serde_json::from_str::<Calculator>(&lines(&[4])).is_err());
        assert!(serde_json::from_str::<Calculator>(&lines(&[0])).is_err());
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

    /// A program with label 1 computing 1/x and, at label A, a SOLVE of it from 0 and 1.
    fn solving_program() -> Calculator {
        with_program("f SST sqrt 0 ENTER 1 f / 1 STO 1 g GSB f SST 1 1/x")
    }

    #[test]
    fn an_error_in_the_function_abandons_the_solve() {
        // As a program line: the return line and the marker are both dropped.
        let mut c = solving_program();
        let free = c.memory_status().uncommitted_registers;
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        // 1/0 at the first evaluation.
        assert_eq!(c.display().text, "Error 0");
        assert!(c.solver.is_none());
        assert_eq!(c.returns, ReturnStack::default());
        c.press_keys("ENTER").unwrap();
        assert_eq!(c.memory_status().uncommitted_registers, free);
        // From the keyboard.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "Error 0");
        assert!(c.solver.is_none());
        assert_eq!(c.returns, ReturnStack::default());
    }

    #[test]
    fn a_halted_solve_has_its_marker_and_return_line() {
        let mut c = with_program("f SST sqrt 0 ENTER 1 f / 1 g GSB f SST 1 R/S 1/x");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        let run = c.solver.as_ref().expect("the SOLVE is in progress");
        assert!(run.in_program);
        // The SOLVE's own return line (the line after it) under the marker.
        assert_eq!(c.returns.entries(), &[Return::Line(6), Return::Solver]);
        // Keyboard RTN drops both.
        c.press_keys("g GSB").unwrap();
        assert!(c.solver.is_none());
        assert!(c.returns.entries().is_empty());
        // From the keyboard there is only the marker.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.returns.entries(), &[Return::Solver]);
    }

    #[test]
    fn a_descriptor_in_x_at_the_return_is_error_1() {
        // The function leaves matrix A's descriptor in X.
        let mut c = with_program("f SST sqrt 0 ENTER 1 f / 1 g GSB f SST 1 RCL CHS sqrt");
        let free = c.memory_status().uncommitted_registers;
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "Error 1");
        // The program stops at the RTN (the automatic one after the last line).
        assert!(c.solver.is_none());
        assert_eq!(c.returns, ReturnStack::default());
        c.press_keys("ENTER").unwrap();
        assert_eq!(c.memory_status().uncommitted_registers, free);
        // From the keyboard too.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "Error 1");
        assert!(c.solver.is_none());
        assert_eq!(c.returns, ReturnStack::default());
    }

    #[test]
    fn a_keyboard_solve_clears_the_returns_left_by_a_halted_program() {
        // Label 2 halts inside a subroutine of label 1, and label 3 is the function.
        let mut c = with_program("f SST 1 GSB 2 g GSB f SST 2 R/S g GSB f SST 3 R/S g GSB");
        c.press_keys("GSB 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.returns.entries(), &[Return::Line(3)]);
        c.press_keys("0 ENTER 1 f / 3").unwrap();
        while c.step(100) != RunState::Stopped {}
        // Halted inside the function with only the solver's marker pending.
        assert_eq!(c.returns.entries(), &[Return::Solver]);
        // A second keyboard SOLVE while that one is halted starts afresh (no Error 7).
        c.press_keys("0 ENTER 1 f / 3").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.returns.entries(), &[Return::Solver]);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_a_solver_that_disagrees_with_the_markers() {
        let mut c = with_program("f SST 1 R/S 1/x");
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok(), "{json}");
        let marker = "\"returns\":[\"Solver\"]";
        assert!(json.contains(marker), "{json}");
        let with = |new: &str| json.replace(marker, &format!("\"returns\":{new}"));
        // A solver without its marker, two markers, and stale returns under one marker.
        assert!(serde_json::from_str::<Calculator>(&with("[]")).is_err());
        assert!(serde_json::from_str::<Calculator>(&with("[\"Solver\",\"Solver\"]")).is_err());
        assert!(serde_json::from_str::<Calculator>(&with("[{\"Line\":2},\"Solver\"]")).is_ok());
        // A marker without a solver.
        let mut idle = with_program("f SST 1 1/x");
        idle.press_keys("ENTER").unwrap();
        let json = serde_json::to_string(&idle).unwrap();
        let tampered = json.replace("\"returns\":[]", "\"returns\":[\"Solver\"]");
        assert_ne!(tampered, json);
        assert!(serde_json::from_str::<Calculator>(&tampered).is_err());
        // A SOLVE run as a program line needs a return line under its marker.
        let json = serde_json::to_string(&c).unwrap();
        let program_line = json.replace("\"in_program\":false", "\"in_program\":true");
        assert_ne!(program_line, json);
        assert!(serde_json::from_str::<Calculator>(&program_line).is_err());
        // The function must start at a label of the program.
        let entry = json.replace("\"entry\":1", "\"entry\":2");
        assert_ne!(entry, json);
        assert!(serde_json::from_str::<Calculator>(&entry).is_err());
        let entry = json.replace("\"entry\":1", "\"entry\":9");
        assert!(serde_json::from_str::<Calculator>(&entry).is_err());
        // Five registers are held: a pool that is full otherwise does not fit them.
        let full = json.replace("\"highest\":19", "\"highest\":65");
        assert_ne!(full, json);
        assert!(serde_json::from_str::<Calculator>(&full).is_err());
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
