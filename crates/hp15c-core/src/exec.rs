//! Running programs: the run state, the return stack and the executor behind
//! [`Calculator::step`].
//!
//! The program position ([`Program::current`](crate::Program::current)) is the line that
//! runs next, except that line 000 holds nothing and runs line 001. A line that runs
//! without branching moves the position to the next line.
//!
//! Moving past the last line acts as `RTN` in a running program. When `SST` or `R/S`
//! stops the program there, the position is line 000 and the returns stay pending. An
//! `SST` or `R/S` from line 000 first acts as that `RTN`, so line 001 runs only if no
//! return is pending. A line that skips the next one, on the last line, goes on at line
//! 001. The original firmware does all of this.
//!
//! SOLVE and ∫ run the user's function through the same executor: each evaluation pushes a
//! `Return::Solver` or `Return::Integrator` marker and branches to the label, and the
//! `RTN` that pops the marker hands f(x) to the solver or the integrator instead of
//! returning to a line. A SOLVE can run inside the function of a ∫ and a ∫ inside the
//! function of a SOLVE, so both markers can be pending at once.

use crate::Calculator;
use crate::entry::Entry;
use crate::error::Error;
use crate::math::integrate::{Integrator, Step as IntegrateStep};
use crate::math::solve::{Solver, Step};
use crate::matrix::Value;
use crate::memory::{self, PoolUsage};
use crate::number::Real;
use crate::op::{Label, Op, Target};

/// The state of program execution: stopped, running or paused.
///
/// [`Calculator::run_state`] returns it, and [`Calculator::step`] advances a running
/// program and returns the new state.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, RunState};
///
/// let mut calc = Calculator::new();
/// assert_eq!(calc.run_state(), RunState::Stopped);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RunState {
    /// No program is running: it halted, or none was started.
    #[default]
    Stopped,
    /// A program is running and has more lines to execute.
    Running,
    /// A `PSE` line just ran, and the next [`Calculator::step`] continues the program.
    Paused,
}

/// [`RunState`] plus what a pause carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) enum Run {
    #[default]
    Stopped,
    Running,
    Paused {
        /// Whether the program ends, as an `RTN` does, when the pause is over: the `PSE`
        /// was the last line.
        end_after: bool,
    },
}

impl Run {
    /// Returns the state a caller of [`Calculator::run_state`] sees.
    pub(crate) fn state(self) -> RunState {
        match self {
            Run::Stopped => RunState::Stopped,
            Run::Running => RunState::Running,
            Run::Paused { .. } => RunState::Paused,
        }
    }
}

/// The most subroutine calls that can be pending at once.
pub(crate) const MAX_RETURNS: usize = 7;

/// Where a pending return goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) enum Return {
    /// Back to this line, the line after a `GSB` (or after a SOLVE or ∫ run as a program
    /// line).
    /// It can be one past the last line; running it acts as another `RTN`.
    Line(usize),
    /// Back to the solver of the SOLVE in progress, which takes f(x) from X. A marker is
    /// pushed for every evaluation of the function, so it counts as a pending return, and
    /// there is at most one (SOLVE cannot be nested).
    Solver,
    /// Back to the integrator of the ∫ in progress, which takes f(x) from X. Pushed for
    /// every evaluation like [`Return::Solver`], and at most one (∫ cannot be nested).
    Integrator,
}

/// The pending returns, innermost last. At most [`MAX_RETURNS`].
///
/// While a SOLVE or ∫ runs as a program line, the entry under its [`Return::Solver`] or
/// [`Return::Integrator`] marker is the [`Return::Line`] for the line after it.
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
    /// Returns the pending returns, outermost first.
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

    /// Returns the line that a `RTN` in a program of `len` lines goes to and how many
    /// entries it takes, or `None` if there is no such line: nothing is pending, or f(x)
    /// goes to a SOLVE or ∫.
    fn next_line(&self, len: usize) -> Option<(usize, usize)> {
        for (i, entry) in self.0.iter().rev().enumerate() {
            match *entry {
                Return::Line(line) if line <= len => return Some((line, i + 1)),
                // A line past the end returns again.
                Return::Line(_) => {}
                Return::Solver | Return::Integrator => return None,
            }
        }
        None
    }

    /// Drops the entries a SOLVE or ∫ added: everything from its `marker` up, and the
    /// return line under the marker if it ran as a program line. Nothing happens if the
    /// marker is not there, for instance because an outer SOLVE or ∫ was dropped first.
    fn drop_iteration(&mut self, marker: Return, in_program: bool) {
        if let Some(at) = self.0.iter().rposition(|r| *r == marker) {
            self.0.truncate(at);
            if in_program && matches!(self.0.last(), Some(Return::Line(_))) {
                self.0.pop();
            }
        }
    }
}

/// A SOLVE or a ∫ in progress: its search, where the function starts and what it needs
/// to finish.
///
/// A SOLVE ([`SolverRun`]) exists exactly while a [`Return::Solver`] marker is on the
/// return stack. A ∫ ([`IntegratorRun`]) exists while a [`Return::Integrator`] marker
/// is, or while the function's RTN is handing f(x) to it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct IterationRun<S> {
    /// The search or the integration.
    state: S,
    /// The line of the function's label.
    pub(crate) entry: usize,
    /// Whether it was run as a program line, which pushed a return line under the first
    /// marker.
    pub(crate) in_program: bool,
}

/// What a SOLVE needs besides its search: what the last run of the function left in Y,
/// which ends up in T.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct SolverState {
    search: Solver,
    last_y: Value,
}

/// A SOLVE in progress.
pub(crate) type SolverRun = IterationRun<SolverState>;

/// A ∫ in progress.
pub(crate) type IntegratorRun = IterationRun<Integrator>;

/// Where program execution stands: whether a program runs, what it returns to, and the
/// SOLVE or ∫ in progress.
///
/// The parts depend on one another: a SOLVE or ∫ in progress has exactly one marker on
/// `returns` (see [`IterationRun`]), and `returns` points into the program. The checks
/// that tie them to the program and the calculator mode are in `persist.rs`.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Execution {
    /// Whether a program is stopped, running or paused.
    pub(crate) run: Run,
    /// The pending subroutine returns, and the SOLVE and ∫ markers.
    pub(crate) returns: ReturnStack,
    /// The SOLVE in progress, if any.
    pub(crate) solver: Option<SolverRun>,
    /// The ∫ in progress, if any.
    pub(crate) integrator: Option<IntegratorRun>,
}

/// Which of the two iterations a start, a return or a finish is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Solve,
    Integrate,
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
    /// `SOLVE` or `∫` started: the position is already at the function.
    Started,
}

impl Calculator {
    /// Returns the state of the running program: stopped, running or paused.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RunState};
    ///
    /// let mut calc = Calculator::new();
    /// // LBL A, 2, ×, RTN: doubles X.
    /// calc.press_keys("g R/S f SST sqrt 2 * g GSB g R/S")?;
    /// assert_eq!(calc.run_state(), RunState::Stopped);
    /// // f A starts the program.
    /// calc.press_keys("5 f sqrt")?;
    /// assert_eq!(calc.run_state(), RunState::Running);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn run_state(&self) -> RunState {
        self.execution.run.state()
    }

    /// Runs the program for at most `max_ops` lines and returns the new state.
    ///
    /// Start a program from the keyboard with `R/S` (from the current line) or `GSB` and
    /// a label (including `f A` to `f E`), then call `step` until it returns
    /// [`RunState::Stopped`]:
    ///
    /// - [`RunState::Running`]: the program has more lines; call `step` again. The
    ///   display shows `running`.
    /// - [`RunState::Paused`]: a `PSE` line just ran. Show the display (X) for about a
    ///   second, then call `step` again.
    /// - [`RunState::Stopped`]: the program ended at `R/S`, at an `RTN` with nothing to
    ///   return to, or at an error, which the display shows. It is also returned when no
    ///   program was running.
    ///
    /// A SOLVE or ∫ started from the keyboard also runs as a program that `step`
    /// advances.
    ///
    /// Functions and number entry work as they do from the keyboard. Instructions that
    /// control the program can differ. For example, `R/S` stops the program, `RTN` goes
    /// back to the line after the `GSB`, `GTO` and `GSB` keep the pending returns, and a
    /// SOLVE line that finds no root skips the next line instead of showing Error 8.
    ///
    /// Pressing a key on the calculator while the program runs or is paused stops it.
    /// Bounding `max_ops` keeps an endless loop from hanging the caller. With a `max_ops`
    /// of 0 nothing runs. [`Driver`](crate::Driver) calls `step` and times the `PSE` pause
    /// for a front end.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RunState};
    ///
    /// let mut calc = Calculator::new();
    /// // LBL A, 2, ×, RTN: doubles X.
    /// calc.press_keys("g R/S f SST sqrt 2 * g GSB g R/S")?;
    /// calc.press_keys("5 f sqrt")?; // f A
    /// assert_eq!(calc.run_state(), RunState::Running);
    /// assert_eq!(calc.display().text, " running");
    /// let mut state = calc.step(2);
    /// while state != RunState::Stopped {
    ///     state = calc.step(100);
    /// }
    /// assert_eq!(calc.display().text, "10.0000");
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    ///
    /// An endless loop stays running however many lines each call runs:
    ///
    /// ```
    /// use hp15c_core::{Calculator, Key, RunState};
    ///
    /// let mut calc = Calculator::new();
    /// // LBL A, GTO A.
    /// calc.press_keys("g R/S f SST sqrt GTO sqrt g R/S f sqrt")?;
    /// assert_eq!(calc.step(1000), RunState::Running);
    /// // A key stops it.
    /// calc.press(Key::D1);
    /// assert_eq!(calc.run_state(), RunState::Stopped);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn step(&mut self, max_ops: usize) -> RunState {
        self.counting_mut(|c| c.step_impl(max_ops))
    }

    fn step_impl(&mut self, max_ops: usize) -> RunState {
        if max_ops == 0 {
            return self.execution.run.state();
        }
        if let Run::Paused { end_after } = self.execution.run {
            self.execution.run = Run::Running;
            if end_after {
                self.run_past_end();
            }
        }
        for _ in 0..max_ops {
            if self.execution.run != Run::Running {
                break;
            }
            self.run_line(false);
        }
        self.execution.run.state()
    }

    /// Stops the program and ends any number still being keyed in.
    pub(crate) fn stop(&mut self) {
        self.execution.run = Run::Stopped;
        self.end_entry();
    }

    /// Executes an op from the keyboard when no program is running.
    ///
    /// In Run mode this is where `GTO`, `GSB`, `SOLVE`, `∫`, `RTN`, `R/S` and `SST` take
    /// effect; every other op is just [`Calculator::execute`]d.
    pub(crate) fn press_op(&mut self, op: Op) -> Result<(), Error> {
        if self.program_mode {
            return self.execute(op).map(drop);
        }
        let program_entry =
            op == Op::SingleStep && self.entry.as_ref().is_some_and(Entry::started_by_program);
        // Any key but SST makes the number being keyed in the user's own.
        if let Some(entry) = &mut self.entry {
            entry.set_from_program(false);
        }
        match op {
            Op::Gto(target) | Op::Gsb(target) => {
                self.end_entry();
                let to = self.resolve_target(target, self.program.current())?;
                self.execute(op)?;
                self.program.go_to(to)?;
                // From the keyboard both GTO and GSB clear the pending returns.
                self.clear_returns();
                if matches!(op, Op::Gsb(_)) {
                    self.execution.run = Run::Running;
                }
            }
            Op::Solve(label) => {
                self.end_entry();
                self.start_solve(label, None)?;
                self.execution.run = Run::Running;
            }
            Op::Integrate(label) => {
                self.end_entry();
                self.start_integrate(label, None)?;
                // Equal limits finish at once and leave the program stopped at line 000.
                if self.execution.integrator.is_some() {
                    self.execution.run = Run::Running;
                }
            }
            Op::Rtn => {
                self.execute(op)?;
                self.clear_returns();
                self.program.rewind();
            }
            Op::RunStop => {
                self.execute(op)?;
                self.execution.run = Run::Running;
            }
            Op::SingleStep => self.single_step(program_entry)?,
            _ => {
                self.execute(op)?;
            }
        }
        Ok(())
    }

    /// `SST` from the keyboard: ends the number being keyed in, runs the line at the
    /// program position and stops.
    ///
    /// `continue_entry` says that the number being keyed in was started by a program line
    /// run with `SST`.
    ///
    /// - A digit-entry line (digit, `.`, EEX, CHS) leaves the number it keys in open, so
    ///   the display shows it as typed (hardware check 72).
    /// - If `continue_entry` and the line is another digit-entry line, the number is not
    ///   ended first and the line continues it, as in a running program (hardware check
    ///   99). A number keyed in at the keyboard is ended first (Owner's Handbook,
    ///   appendix B).
    /// - A number that the last line of the program keys in stays open too, but the next
    ///   `SST` ends it.
    /// - A SOLVE or ∫ line starts the search and also runs the function's LBL line, so it
    ///   stops at the line after the label (check 72).
    /// - At line 000 it takes the pending return first, and runs the line that goes to. A
    ///   SOLVE or ∫ that waits for f(x) takes X instead.
    fn single_step(&mut self, continue_entry: bool) -> Result<(), Error> {
        let line = self.next_line().unwrap_or(0);
        let line_op = self.program.line(line);
        let keys_digits = line_op.is_some_and(|op| !op.terminates_entry() && op != Op::Backspace);
        if !(continue_entry && keys_digits && self.entry.is_some()) {
            self.execute(Op::SingleStep)?;
        }
        self.execution.run = Run::Running;
        self.run_line(true);
        if matches!(line_op, Some(Op::Solve(_) | Op::Integrate(_)))
            && self.execution.run == Run::Running
            && self.function_starts_here()
        {
            self.run_line(true);
        }
        if self.execution.run == (Run::Paused { end_after: true }) {
            self.set_line(0);
        }
        let keeps_entry = keys_digits && self.entry.is_some();
        if self.execution.run != Run::Stopped {
            self.execution.run = Run::Stopped;
            if !keeps_entry {
                self.end_entry();
            }
        }
        if let Some(entry) = &mut self.entry {
            entry.set_from_program(keeps_entry && self.program.current() == line + 1);
        }
        Ok(())
    }

    /// Returns `true` if the position is at the label line where the SOLVE or ∫ in
    /// progress starts its function, as right after the SOLVE or ∫ line started it.
    fn function_starts_here(&self) -> bool {
        let at = self.program.current();
        self.execution
            .solver
            .as_ref()
            .is_some_and(|r| r.entry == at)
            || self
                .execution
                .integrator
                .as_ref()
                .is_some_and(|r| r.entry == at)
    }

    /// Runs the line at the program position and moves the position. An error stops the
    /// program with the position on the failing line.
    ///
    /// A SOLVE or ∫ in progress and its return markers stay, so R/S runs the failing line
    /// again and the iteration goes on (hardware checks 28b and 63).
    ///
    /// `stepping` says that the program stops after this line, which matters past the last
    /// one (see the module documentation).
    fn run_line(&mut self, stepping: bool) {
        let Some(line) = self.next_line() else {
            self.return_or_stop();
            return;
        };
        if self.program.current() == 0
            && let Some((_, taken)) = self.execution.returns.next_line(self.program.len())
        {
            for _ in 0..taken {
                self.execution.returns.pop();
            }
        }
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
            Ok(Flow::Next) if stepping && line >= self.program.len() => self.set_line(0),
            Ok(Flow::Next) => self.advance(line + 1),
            Ok(Flow::Skip) => self.advance(line + 2),
            Ok(Flow::Jump(to)) => self.set_line(to),
            Ok(Flow::Call { to, ret }) => {
                self.execution.returns.push(Return::Line(ret));
                self.set_line(to);
            }
            Ok(Flow::Started) => {}
            Ok(Flow::Return) => self.return_or_stop(),
            Ok(Flow::Halt) => {
                self.advance_or_rewind(line + 1);
                self.stop();
            }
            Ok(Flow::Pause) => {
                // At the last line, pause first; the next `step` runs the automatic RTN.
                let end_after = line + 1 > self.program.len();
                self.set_line(if end_after { line } else { line + 1 });
                if self.execution.run == Run::Running {
                    self.execution.run = Run::Paused { end_after };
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
        if let Op::Integrate(label) = op {
            self.end_entry();
            self.start_integrate(label, Some(line))?;
            return Ok(Flow::Started);
        }
        let to = match op {
            Op::Gto(target) | Op::Gsb(target) => Some(self.resolve_target(target, line)?),
            _ => None,
        };
        if matches!(op, Op::Gsb(_)) && self.execution.returns.is_full() {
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

    /// Returns the line a `GTO` or `GSB` at line `from` goes to.
    ///
    /// `I` holding a matrix descriptor goes to the label of the matrix's letter, A to E.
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
                Value::Matrix(name) => Label::from(name),
                Value::Number(i) => {
                    let index = self.index_magnitude()?;
                    // From -1 to 0 the integer part is 0, which has no sign: label 0. The
                    // original firmware does this.
                    if i.is_negative() && index != 0 {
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

    /// Moves to `line`. One past the last line acts as `RTN`, and a line after that, which
    /// a skip on the last line gives, is line 001.
    fn advance(&mut self, line: usize) {
        let len = self.program.len();
        if line <= len {
            self.set_line(line);
        } else if line == len + 1 {
            self.run_past_end();
        } else {
            self.set_line(1);
        }
    }

    /// Acts as the `RTN` that a running program has after its last line.
    fn run_past_end(&mut self) {
        self.end_entry();
        // As for a `RTN` in the program (see `Calculator::execute`).
        self.stack.set_lift(true);
        self.stack.set_clear_imaginary(true);
        self.return_or_stop();
    }

    /// Moves to `line`, or to line 000 if there is no such line.
    fn advance_or_rewind(&mut self, line: usize) {
        self.set_line(if line > self.program.len() { 0 } else { line });
    }

    /// Returns the line that an `SST` or `R/S` runs next, or `None` if the position is line
    /// 000 and a SOLVE or ∫ waits for f(x).
    ///
    /// From line 000 this is the line the pending returns lead to, or line 001 if there
    /// are none.
    pub(crate) fn next_line(&self) -> Option<usize> {
        let returns = &self.execution.returns;
        match self.program.current() {
            0 => match returns.next_line(self.program.len()) {
                Some((line, _)) => Some(line),
                None if returns.0.iter().all(|r| matches!(r, Return::Line(_))) => Some(1),
                None => None,
            },
            line => Some(line),
        }
    }

    /// `RTN`: continues at the last pending return line, or stops at line 000 if there is
    /// none.
    ///
    /// A return line past the last line returns again. A solver or integrator marker
    /// hands f(x) to the solver or integrator (see [`Calculator::solver_returned`] and
    /// [`Calculator::integrator_returned`]).
    fn return_or_stop(&mut self) {
        self.end_entry();
        loop {
            match self.execution.returns.pop() {
                Some(Return::Line(line)) if line <= self.program.len() => {
                    self.set_line(line);
                    return;
                }
                Some(Return::Line(_)) => {}
                Some(Return::Solver) => {
                    self.solver_returned();
                    return;
                }
                Some(Return::Integrator) => {
                    self.integrator_returned();
                    return;
                }
                None => {
                    self.halt_at_start();
                    return;
                }
            }
        }
    }

    /// Empties the return stack and drops the SOLVE and the ∫ in progress, if any: no
    /// marker is left for them to return to.
    ///
    /// Every operation that clears the pending returns (RTN, GSB, GTO label, GTO I and
    /// CLEAR PRGM from the keyboard, GTO CHS nnn, an edit or a load of the program) goes
    /// through here.
    pub(crate) fn clear_returns(&mut self) {
        self.execution.returns.clear();
        self.execution.solver = None;
        self.execution.integrator = None;
    }

    /// Returns the pool registers a SOLVE and a ∫ in progress hold.
    ///
    /// See [`memory::iteration_registers`].
    pub(crate) fn iteration_registers(&self) -> usize {
        memory::iteration_registers(
            self.execution.solver.is_some(),
            self.execution.integrator.is_some(),
        )
    }

    /// Starts SOLVE with the function at `label`, from the estimates in Y and X: from the
    /// program line `line`, or from the keyboard if `line` is `None`. The position moves
    /// to the function and the first run of it is set up.
    ///
    /// Errors and return handling are those of `start_iteration`.
    fn start_solve(&mut self, label: Label, line: Option<usize>) -> Result<(), Error> {
        let (entry, y, x) = self.start_iteration(Kind::Solve, label, line)?;
        let search = Solver::new(y, x);
        let first = search.pending();
        self.execution.solver = Some(IterationRun {
            state: SolverState {
                search,
                last_y: Value::Number(Real::ZERO),
            },
            entry,
            in_program: line.is_some(),
        });
        self.begin_evaluation(first, entry, Return::Solver);
        Ok(())
    }

    /// Does the checks and the return handling that SOLVE and ∫ share when they start.
    ///
    /// It returns the line of the function's label and the numbers in Y and X.
    ///
    /// Run as a program line, the iteration keeps a return to the line after it on the
    /// return stack; every run of the function then needs one more entry. From the
    /// keyboard it keeps none (Owner's Handbook p. 192) and, like a keyboard GSB, first
    /// clears the return stack and drops any SOLVE or ∫ halted earlier.
    ///
    /// # Errors
    ///
    /// In this order: [`Error::RecursiveSolve`] when a program line meets an iteration of
    /// the same kind in progress, [`Error::ImproperLine`] if the label is not in the
    /// program, [`Error::SubroutineTooDeep`] if the return stack has no room (program line
    /// only), [`Error::InsufficientMemory`] if the pool registers of the iteration (5 for
    /// SOLVE, 23 for ∫, counting those the other one in progress already holds) are not
    /// free, and [`Error::ImproperMatrixOperation`] for a descriptor in X or Y. Nothing
    /// changes.
    fn start_iteration(
        &mut self,
        kind: Kind,
        label: Label,
        line: Option<usize>,
    ) -> Result<(usize, Real, Real), Error> {
        let in_program = line.is_some();
        let (solving, integrating) = (
            self.execution.solver.is_some(),
            self.execution.integrator.is_some(),
        );
        let running = match kind {
            Kind::Solve => solving,
            Kind::Integrate => integrating,
        };
        if in_program && running {
            return Err(Error::RecursiveSolve);
        }
        let from = line.unwrap_or_else(|| self.program.current());
        let entry = self
            .program
            .find_label(label, from)
            .ok_or(Error::ImproperLine)?;
        if in_program && self.execution.returns.len() + 2 > MAX_RETURNS {
            return Err(Error::SubroutineTooDeep);
        }
        // A keyboard start drops the other iteration halted earlier, so only a program
        // line keeps one.
        PoolUsage {
            iteration_registers: memory::iteration_registers(
                kind == Kind::Solve || (in_program && solving),
                kind == Kind::Integrate || (in_program && integrating),
            ),
            ..self.pool()
        }
        .check()?;
        let (y, x) = (self.stack.number_y()?, self.stack.number_x()?);
        if let Some(line) = line {
            self.execution.returns.push(Return::Line(line + 1));
        } else {
            self.clear_returns();
        }
        Ok((entry, y, x))
    }

    /// Sets up one run of the user's function at `x`: x in X, Y, Z and T (and zero in the
    /// imaginary X, Y, Z and T in complex mode), stack lift
    /// enabled so that the function's first number lifts it (p. 181), a `marker` to return
    /// to the solver or integrator, and the position at the function's label.
    fn begin_evaluation(&mut self, x: Real, entry: usize, marker: Return) {
        self.stack.fill_real(x);
        self.stack.set_lift(true);
        self.stack.set_clear_imaginary(true);
        self.execution.returns.push(marker);
        self.set_line(entry);
    }

    /// Takes f(x), the real part of X, when the function returns, and gives it to the
    /// solver, which sets up the next run or finishes.
    ///
    /// A descriptor in X is Error 1, which stops the program and abandons the SOLVE.
    fn solver_returned(&mut self) {
        let Some(mut run) = self.execution.solver.take() else {
            self.halt_at_start();
            return;
        };
        run.state.last_y = self.stack.y_value();
        let Some(f) = self.iteration_result(run.in_program) else {
            return;
        };
        match run.state.search.feed(f) {
            Step::Evaluate(x) => {
                let entry = run.entry;
                self.execution.solver = Some(run);
                self.begin_evaluation(x, entry, Return::Solver);
            }
            Step::Done(solution) => {
                self.stack.set_real_stack(
                    solution.x,
                    solution.previous,
                    solution.f,
                    run.state.last_y,
                );
                self.stack.set_lift(true);
                self.stack.set_clear_imaginary(true);
                if !run.in_program && !solution.root {
                    self.error = Some(Error::NoRoot);
                }
                // A root continues at the next line, no root skips it (p. 192).
                self.finish_iteration(run.in_program, usize::from(!solution.root));
            }
        }
    }

    /// Returns the number the function returned in X for the solver or the integrator.
    ///
    /// A descriptor in X is Error 1: it drops the return line of a program-line
    /// iteration, stops the program and abandons the SOLVE and the ∫, and gives `None`.
    fn iteration_result(&mut self, in_program: bool) -> Option<Real> {
        match self.stack.number_x() {
            Ok(f) => Some(f),
            Err(e) => {
                if in_program {
                    self.execution.returns.pop();
                }
                self.error = Some(e);
                self.abandon_iterations();
                self.stop();
                None
            }
        }
    }

    /// Ends a SOLVE or ∫ whose result is already in the stack. A program line continues
    /// at its return line plus `skip` lines (running past the last line acts as `RTN`);
    /// the keyboard stops at line 000 with X showing.
    fn finish_iteration(&mut self, in_program: bool, skip: usize) {
        let ret = if in_program {
            self.execution.returns.pop()
        } else {
            None
        };
        match ret {
            Some(Return::Line(ret)) => self.advance(ret + skip),
            _ => self.halt_at_start(),
        }
    }

    /// Stops the program at line 000.
    fn halt_at_start(&mut self) {
        self.set_line(0);
        self.stop();
    }

    /// Starts ∫ with the function at `label`, from the limits in Y and X: from the
    /// program line `line`, or from the keyboard if `line` is `None`. The position moves
    /// to the function and the first run of it is set up.
    ///
    /// Errors and return handling are those of `start_iteration`. The digit count of the
    /// uncertainty comes from the display format: FIX is absolute, SCI and ENG relative, with
    /// the signed digit count that `FIX I` and the like keep below the 0 to 9 that
    /// [`crate::Notation`] shows.
    fn start_integrate(&mut self, label: Label, line: Option<usize>) -> Result<(), Error> {
        let (entry, a, b) = self.start_iteration(Kind::Integrate, label, line)?;
        let state = Integrator::new(a, b, self.display_format);
        let first = state.status();
        self.execution.integrator = Some(IterationRun {
            state,
            entry,
            in_program: line.is_some(),
        });
        self.continue_integration(first);
        Ok(())
    }

    /// Acts on what the integrator wants next: a run of the function at the next x, or the
    /// end of the ∫ (a program line continues at the line after it, the keyboard stops at
    /// line 000 with X showing).
    fn continue_integration(&mut self, step: IntegrateStep) {
        let Some(run) = self.execution.integrator.take() else {
            return;
        };
        match step {
            IntegrateStep::Evaluate(x) => {
                let entry = run.entry;
                self.stack.set_real_last_x(run.state.approximation());
                self.execution.integrator = Some(run);
                self.begin_evaluation(x, entry, Return::Integrator);
            }
            IntegrateStep::Done(integral) => {
                let (a, b) = run.state.limits();
                self.stack.set_real_stack(
                    integral.value,
                    integral.uncertainty,
                    b,
                    Value::Number(a),
                );
                self.stack.set_real_last_x(integral.value);
                self.stack.set_lift(true);
                self.stack.set_clear_imaginary(true);
                if integral.overflow {
                    self.flags.set_overflow(true);
                }
                self.finish_iteration(run.in_program, 0);
            }
        }
    }

    /// Takes f(x), the real part of X, when the function returns, and gives it to the
    /// integrator, which sets up the next run or finishes.
    ///
    /// A descriptor in X is Error 1, which stops the program and abandons the ∫.
    fn integrator_returned(&mut self) {
        let Some(mut run) = self.execution.integrator.take() else {
            self.halt_at_start();
            return;
        };
        let Some(f) = self.iteration_result(run.in_program) else {
            return;
        };
        let step = run.state.feed(f);
        self.execution.integrator = Some(run);
        self.continue_integration(step);
    }

    /// Drops the SOLVE and the ∫ in progress and the returns they added, after a
    /// descriptor in X at the function's return (Error 1) stopped the program. Other
    /// errors in the function keep them (see `run_line`).
    fn abandon_iterations(&mut self) {
        if let Some(run) = self.execution.solver.take() {
            self.execution
                .returns
                .drop_iteration(Return::Solver, run.in_program);
        }
        if let Some(run) = self.execution.integrator.take() {
            self.execution
                .returns
                .drop_iteration(Return::Integrator, run.in_program);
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
    #[cfg(feature = "serde")]
    use crate::Digit;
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
            if c.display().text == " Error  5" {
                break;
            }
        }
        assert_eq!(c.display().text, " Error  5");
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
        let unknown = json.replace("\"run\":\"Running\"", "\"run\":\"Flying\"");
        assert_ne!(unknown, json);
        assert!(serde_json::from_str::<Calculator>(&unknown).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_paused_program_round_trips_with_what_follows_the_pause() {
        // PSE as the last line: the pause is followed by the automatic RTN.
        let mut c = with_program("f R/S");
        c.press_keys("R/S").unwrap();
        assert_eq!(c.step(10), RunState::Paused);
        let json = serde_json::to_string(&c).unwrap();
        assert!(
            json.contains("\"run\":{\"Paused\":{\"end_after\":true}}"),
            "{json}"
        );
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.run_state(), RunState::Paused);
        let mut back = back;
        assert_eq!(back.step(10), RunState::Stopped);
        assert_eq!(c.step(10), RunState::Stopped);
        assert_eq!(back, c);
    }

    /// A program with label 1 computing 1/x and, at label A, a SOLVE of it from 0 and 1.
    fn solving_program() -> Calculator {
        with_program("f SST sqrt 0 ENTER 1 f / 1 STO 1 g GSB f SST 1 1/x")
    }

    /// Hardware check 23: `LBL A, GSB 1, 9, RTN, LBL 1, 1, R/S, 2, RTN`. After `f A`
    /// stops at 1, `GTO 1` from the keyboard drops the pending return, so the final RTN
    /// does not go back to the 9.
    #[test]
    fn keyboard_gto_clears_the_pending_returns() {
        let mut c = with_program("f SST sqrt GSB 1 9 g GSB f SST 1 1 R/S 2 g GSB");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "1.0000");
        assert!(c.execution.returns.len() > 0);
        c.press_keys("GTO 1").unwrap();
        assert_eq!(c.execution.returns.len(), 0);
        c.press_keys("R/S").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "1.0000");
        c.press_keys("R/S").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "2.0000");
    }

    #[test]
    fn keyboard_gto_indirect_clears_the_pending_returns() {
        let mut c = with_program("f SST sqrt GSB 1 9 g GSB f SST 1 1 R/S 2 g GSB");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert!(c.execution.returns.len() > 0);
        c.press_keys("1 STO TAN GTO TAN").unwrap();
        assert_eq!(c.execution.returns.len(), 0);
    }

    #[test]
    fn keyboard_gto_to_a_missing_label_keeps_the_returns() {
        let mut c = with_program("f SST sqrt GSB 1 9 g GSB f SST 1 1 R/S 2 g GSB");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        let pending = c.execution.returns.clone();
        c.press_keys("GTO 5").unwrap();
        assert_eq!(c.display().text, " Error  4");
        assert_eq!(c.execution.returns, pending);
    }

    #[test]
    fn keyboard_gto_drops_a_pending_solve() {
        let mut c = with_program("f SST sqrt 0 ENTER 1 f / 1 g GSB f SST 1 R/S 1/x");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert!(c.execution.solver.is_some());
        c.press_keys("GTO 1").unwrap();
        assert!(c.execution.solver.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
    }

    #[test]
    fn keyboard_gto_drops_a_pending_integral() {
        let mut c = with_program("f SST sqrt 0 ENTER 1 f * 1 g GSB f SST 1 R/S g GSB");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert!(c.execution.integrator.is_some());
        c.press_keys("GTO 1").unwrap();
        assert!(c.execution.integrator.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
    }

    #[test]
    fn an_error_in_the_function_keeps_the_solve() {
        // As a program line: the return line and the marker stay, like a halted SOLVE.
        let mut c = solving_program();
        let free = c.memory_status().uncommitted_registers;
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        // 1/0 at the first evaluation.
        assert_eq!(c.display().text, " Error  0");
        assert!(c.execution.solver.is_some());
        assert_eq!(
            c.execution.returns.entries(),
            &[Return::Line(6), Return::Solver]
        );
        c.press_keys("ENTER").unwrap();
        assert_eq!(c.memory_status().uncommitted_registers, free - 5);
        // A keyboard action that drops a halted SOLVE drops this one.
        c.press_keys("g GSB").unwrap();
        assert!(c.execution.solver.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
        assert_eq!(c.memory_status().uncommitted_registers, free);
        // From the keyboard.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  0");
        assert!(c.execution.solver.is_some());
        assert_eq!(c.execution.returns.entries(), &[Return::Solver]);
    }

    /// Hardware check 28b: with `LBL 0, √x, 2, −, RTN`, `1 CHS ENTER 9 f SOLVE 0` stops
    /// with Error 0 on the √x, and after `←`, `1` R/S the SOLVE goes on to the root 4.
    #[test]
    fn r_s_after_an_error_in_the_function_goes_on_with_the_solve() {
        let mut c = with_program("f SST 0 sqrt 2 - g GSB");
        c.press_keys("1 CHS ENTER 9 f / 0").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  0");
        assert_eq!(c.current_line(), 2);
        c.press_keys("BSP 1 R/S").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "4.0000");
        assert!(c.execution.solver.is_none());
    }

    /// The same for an ∫ (hardware check 63 is another case of it): `RCL (i)` with 70 in
    /// I is Error 3, and after I and R1 are set, R/S runs that line again and the
    /// integral goes on.
    #[test]
    fn r_s_after_an_error_in_the_integrand_goes_on_with_the_integral() {
        let mut c = with_program("f SST 0 RCL COS g GSB");
        c.press_keys("7 0 STO TAN 0 ENTER 1 f * 0").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  3");
        assert_eq!(c.current_line(), 2);
        assert!(c.execution.integrator.is_some());
        assert_eq!(c.execution.returns.entries(), &[Return::Integrator]);
        c.press_keys("BSP 1 STO TAN 5 STO 1 R/S").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, "5.0000");
        assert!(c.execution.integrator.is_none());
    }

    #[test]
    fn a_halted_solve_has_its_marker_and_return_line() {
        let mut c = with_program("f SST sqrt 0 ENTER 1 f / 1 g GSB f SST 1 R/S 1/x");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        let run = c
            .execution
            .solver
            .as_ref()
            .expect("the SOLVE is in progress");
        assert!(run.in_program);
        // The SOLVE's own return line (the line after it) under the marker.
        assert_eq!(
            c.execution.returns.entries(),
            &[Return::Line(6), Return::Solver]
        );
        // Keyboard RTN drops both.
        c.press_keys("g GSB").unwrap();
        assert!(c.execution.solver.is_none());
        assert!(c.execution.returns.entries().is_empty());
        // From the keyboard there is only the marker.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.execution.returns.entries(), &[Return::Solver]);
    }

    #[test]
    fn a_descriptor_in_x_at_the_return_is_error_1() {
        // The function leaves matrix A's descriptor in X.
        let mut c = with_program("f SST sqrt 0 ENTER 1 f / 1 g GSB f SST 1 RCL CHS sqrt");
        let free = c.memory_status().uncommitted_registers;
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  1");
        // The program stops at the RTN (the automatic one after the last line).
        assert!(c.execution.solver.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
        c.press_keys("ENTER").unwrap();
        assert_eq!(c.memory_status().uncommitted_registers, free);
        // From the keyboard too.
        c.press_keys("0 ENTER 1 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  1");
        assert!(c.execution.solver.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
    }

    #[test]
    fn a_keyboard_solve_clears_the_returns_left_by_a_halted_program() {
        // Label 2 halts inside a subroutine of label 1, and label 3 is the function.
        let mut c = with_program("f SST 1 GSB 2 g GSB f SST 2 R/S g GSB f SST 3 R/S g GSB");
        c.press_keys("GSB 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.execution.returns.entries(), &[Return::Line(3)]);
        c.press_keys("0 ENTER 1 f / 3").unwrap();
        while c.step(100) != RunState::Stopped {}
        // Halted inside the function with only the solver's marker pending.
        assert_eq!(c.execution.returns.entries(), &[Return::Solver]);
        // A second keyboard SOLVE while that one is halted starts afresh (no Error 7).
        c.press_keys("0 ENTER 1 f / 3").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.execution.returns.entries(), &[Return::Solver]);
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
        let zero = "{\"negative\":false,\"mantissa\":0,\"exponent\":0}";
        let full = json.replace(
            &format!("{zero}],\"index\""),
            &format!("{zero},{}],\"index\"", vec![zero; 46].join(",")),
        );
        assert_ne!(full, json);
        assert!(serde_json::from_str::<Calculator>(&full).is_err());
    }

    /// A halted ∫ from the keyboard has only its marker; as a program line it has the
    /// return line under it; a keyboard ∫ drops a halted one and any pending returns.
    #[test]
    fn a_halted_integral_has_its_marker_and_return_line() {
        let mut c = with_program("f SST sqrt 0 ENTER 1 f * 1 g GSB f SST 1 R/S g GSB");
        c.press_keys("f sqrt").unwrap();
        while c.step(100) != RunState::Stopped {}
        let run = c
            .execution
            .integrator
            .as_ref()
            .expect("the integral is in progress");
        assert!(run.in_program);
        assert_eq!(
            c.execution.returns.entries(),
            &[Return::Line(6), Return::Integrator]
        );
        assert!(c.execution.solver.is_none());
        assert_eq!(c.iteration_registers(), memory::INTEGRATE_REGISTERS);
        // Keyboard RTN drops both.
        c.press_keys("g GSB").unwrap();
        assert!(c.execution.integrator.is_none());
        assert!(c.execution.returns.entries().is_empty());
        // From the keyboard there is only the marker.
        c.press_keys("0 ENTER 1 f * 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.execution.returns.entries(), &[Return::Integrator]);
        // A second keyboard ∫ while that one is halted starts afresh (no Error 7).
        c.press_keys("0 ENTER 1 f * 1").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.execution.returns.entries(), &[Return::Integrator]);
    }

    /// The program of a SOLVE inside the function of a ∫, halted in the SOLVE's function:
    /// lines 1 to 3 are the ∫'s function, which SOLVEs label 2 (lines 4 to 6).
    fn solve_in_integral() -> Calculator {
        let mut c = with_program("f SST 1 f / 2 g GSB f SST 2 R/S g GSB");
        c.press_keys("0 ENTER 1 f * 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        c
    }

    #[test]
    fn both_markers_are_on_the_return_stack_when_nested() {
        let c = solve_in_integral();
        assert_eq!(
            c.execution.returns.entries(),
            &[Return::Integrator, Return::Line(3), Return::Solver]
        );
        assert!(c.execution.solver.is_some() && c.execution.integrator.is_some());
        // Both together hold 23 registers, not 28.
        assert_eq!(c.iteration_registers(), 23);
        // The reverse nesting: a ∫ in the function of a SOLVE.
        let mut c = with_program("f SST 1 0 x<>y f * 2 g GSB f SST 2 R/S g GSB");
        c.press_keys("1 ENTER 2 f / 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(
            c.execution.returns.entries(),
            &[Return::Solver, Return::Line(5), Return::Integrator]
        );
        assert_eq!(c.iteration_registers(), 23);
    }

    #[test]
    fn an_error_in_the_innermost_function_keeps_both() {
        for keys in [
            "f SST 1 f / 2 g GSB f SST 2 0 1/x g GSB",
            "f SST 1 0 x<>y f * 2 g GSB f SST 2 0 1/x g GSB",
        ] {
            for start in ["1 ENTER 2 f * 1", "1 ENTER 2 f / 1"] {
                let mut c = with_program(keys);
                c.press_keys(start).unwrap();
                while c.step(100) != RunState::Stopped {}
                // ∫ in ∫ and SOLVE in SOLVE are Error 7, the others Error 0; either way
                // the SOLVE or ∫ stay and their markers with them.
                assert!(c.display().text.starts_with(" Error"), "{keys}, {start}");
                assert!(c.execution.solver.is_some() || c.execution.integrator.is_some());
                assert!(!c.execution.returns.entries().is_empty(), "{keys}, {start}");
                assert!(c.iteration_registers() >= 5);
                // A keyboard RTN drops them all.
                c.press_keys("ENTER g GSB").unwrap();
                assert!(c.execution.solver.is_none() && c.execution.integrator.is_none());
                assert_eq!(
                    c.execution.returns,
                    ReturnStack::default(),
                    "{keys}, {start}"
                );
                assert_eq!(c.iteration_registers(), 0);
            }
        }
    }

    #[test]
    fn a_descriptor_in_x_at_the_integrand_return_is_error_1() {
        let mut c = with_program("f SST 1 RCL CHS sqrt g GSB");
        c.press_keys("2 ENTER 2 f SIN sqrt 0 ENTER 1 f * 1")
            .unwrap();
        while c.step(100) != RunState::Stopped {}
        assert_eq!(c.display().text, " Error  1");
        assert!(c.execution.integrator.is_none());
        assert_eq!(c.execution.returns, ReturnStack::default());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_an_integrator_that_disagrees_with_the_markers() {
        let mut c = with_program("f SST 1 R/S 1/x");
        c.press_keys("0 ENTER 1 f * 1").unwrap();
        while c.step(100) != RunState::Stopped {}
        let json = serde_json::to_string(&c).unwrap();
        assert!(serde_json::from_str::<Calculator>(&json).is_ok(), "{json}");
        let marker = "\"returns\":[\"Integrator\"]";
        assert!(json.contains(marker), "{json}");
        let with = |new: &str| json.replace(marker, &format!("\"returns\":{new}"));
        // An integrator without its marker, two markers, and stale returns under one.
        assert!(serde_json::from_str::<Calculator>(&with("[]")).is_err());
        assert!(
            serde_json::from_str::<Calculator>(&with("[\"Integrator\",\"Integrator\"]")).is_err()
        );
        assert!(serde_json::from_str::<Calculator>(&with("[{\"Line\":2},\"Integrator\"]")).is_ok());
        // A solver marker for an integrator.
        assert!(serde_json::from_str::<Calculator>(&with("[\"Solver\"]")).is_err());
        // A marker without an integrator.
        let mut idle = with_program("f SST 1 1/x");
        idle.press_keys("ENTER").unwrap();
        let json = serde_json::to_string(&idle).unwrap();
        let tampered = json.replace("\"returns\":[]", "\"returns\":[\"Integrator\"]");
        assert_ne!(tampered, json);
        assert!(serde_json::from_str::<Calculator>(&tampered).is_err());
        // A ∫ run as a program line needs a return line under its marker.
        let json = serde_json::to_string(&c).unwrap();
        let program_line = json.replace("\"in_program\":false", "\"in_program\":true");
        assert_ne!(program_line, json);
        assert!(serde_json::from_str::<Calculator>(&program_line).is_err());
        // The function must start at a label of the program.
        for bad in ["\"entry\":2", "\"entry\":9"] {
            let entry = json.replace("\"entry\":1", bad);
            assert_ne!(entry, json);
            assert!(serde_json::from_str::<Calculator>(&entry).is_err(), "{bad}");
        }
        // 23 registers are held: a pool that is full otherwise does not fit them. With
        // R2 to R41 (40 registers) and one program register they just fit; one more
        // data register does not.
        let zero = "{\"negative\":false,\"mantissa\":0,\"exponent\":0}";
        let with_highest = |dd: usize| {
            let extra = vec![zero; dd - 19].join(",");
            json.replace(
                &format!("{zero}],\"index\""),
                &format!("{zero},{extra}],\"index\""),
            )
        };
        assert!(serde_json::from_str::<Calculator>(&with_highest(41)).is_ok());
        assert!(serde_json::from_str::<Calculator>(&with_highest(42)).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn nested_runs_round_trip_and_both_must_agree_with_their_markers() {
        let c = solve_in_integral();
        let json = serde_json::to_string(&c).unwrap();
        let back: Calculator = serde_json::from_str(&json).unwrap();
        assert_eq!(back.execution.returns, c.execution.returns);
        // The restored calculator carries on in step with the original: each R/S runs the
        // SOLVE to its next halt, until the ∫ is over.
        let (mut a, mut b) = (c, back);
        for _ in 0..50 {
            for calc in [&mut a, &mut b] {
                calc.press_keys("R/S").unwrap();
                while calc.step(100) != RunState::Stopped {}
            }
            assert_eq!(a.display().text, b.display().text);
            assert_eq!(a.current_line(), b.current_line());
            assert_eq!(a.execution.returns, b.execution.returns);
            if a.execution.integrator.is_none() {
                break;
            }
        }
        assert!(a.execution.integrator.is_none() && b.execution.integrator.is_none());
        // Dropping either marker is rejected.
        let json = serde_json::to_string(&solve_in_integral()).unwrap();
        for new in [
            "[{\"Line\":3},\"Solver\"]",
            "[\"Integrator\",{\"Line\":3}]",
            "[\"Integrator\",\"Solver\"]",
        ] {
            let tampered = json.replace(
                "\"returns\":[\"Integrator\",{\"Line\":3},\"Solver\"]",
                &format!("\"returns\":{new}"),
            );
            assert_ne!(tampered, json);
            assert!(
                serde_json::from_str::<Calculator>(&tampered).is_err(),
                "{new}"
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn the_format_saves_one_signed_count_and_rejects_one_out_of_range() {
        let mut c = Calculator::new();
        c.press_keys("3 CHS STO TAN f 7 TAN").unwrap();
        assert_eq!(c.notation(), crate::Notation::fix(Digit::D0));
        let json = serde_json::to_string(&c).unwrap();
        assert!(
            json.contains("\"display_format\":{\"kind\":\"Fix\",\"count\":-3}"),
            "{json}"
        );
        assert!(serde_json::from_str::<Calculator>(&json).is_ok());
        // A count from -6 to 9 loads, and anything else does not.
        for (new, ok) in [("-6", true), ("0", true), ("1", true), ("9", true)]
            .into_iter()
            .chain([("-7", false), ("10", false)])
        {
            let tampered = json.replace("\"count\":-3", &format!("\"count\":{new}"));
            assert_eq!(
                serde_json::from_str::<Calculator>(&tampered).is_ok(),
                ok,
                "{new}"
            );
        }
        // FIX 4 is the default and pairs with 4.
        let json = serde_json::to_string(&Calculator::new()).unwrap();
        assert!(json.contains("\"count\":4"), "{json}");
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
