//! Saving and restoring a calculator: the serde representation and its checks, and the
//! program text save and load.

use crate::exec::Run;
use crate::keyboard::Overlay;
#[cfg(feature = "serde")]
use crate::memory;
use crate::memory::PoolUsage;
use crate::program_text;
#[cfg(feature = "serde")]
use crate::{
    AngleMode, Error, InternalErrors, Notation, Op, RadixMark,
    display::DigitCount,
    entry::Entry,
    exec::{IntegratorRun, Return, ReturnStack, SolverRun},
    flags::Flags,
    math::prob::Rng,
    matrix::Matrices,
    memory::Memory,
    parser::Parser,
    program::Program,
    stack::Stack,
};
use crate::{Calculator, ProgramTextError};

/// The shape of [`Calculator`] before the shared register pool is checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
pub(crate) struct CalculatorRepr {
    stack: Stack,
    memory: Memory,
    matrices: Matrices,
    flags: Flags,
    parser: Parser,
    entry: Option<Entry>,
    notation: Notation,
    radix_mark: RadixMark,
    angle: AngleMode,
    error: Option<Error>,
    rng: Rng,
    program: Program,
    program_mode: bool,
    overlay: Overlay,
    run: Run,
    returns: ReturnStack,
    solver: Option<SolverRun>,
    integrator: Option<IntegratorRun>,
    digits: DigitCount,
}

#[cfg(feature = "serde")]
impl TryFrom<CalculatorRepr> for Calculator {
    type Error = String;

    fn try_from(v: CalculatorRepr) -> Result<Self, String> {
        let complex = v.flags.complex();
        if complex != v.stack.imaginary().is_some() {
            return Err(format!(
                "flag 8 is {} but the imaginary stack is {}",
                if complex { "set" } else { "clear" },
                if complex { "missing" } else { "present" }
            ));
        }
        if v.overlay == Overlay::Imaginary && (!complex || v.program_mode) {
            return Err("the imaginary X display needs complex mode and Run mode".to_string());
        }
        if v.overlay == Overlay::Mantissa && v.program_mode {
            return Err("the mantissa display needs Run mode".to_string());
        }
        let (dd, pp) = (v.memory.highest(), v.program.registers());
        let elements = v.matrices.count();
        let pool = PoolUsage {
            highest_data_register: dd,
            program_registers: pp,
            complex,
            matrix_elements: elements,
            iteration_registers: memory::iteration_registers(
                v.solver.is_some(),
                v.integrator.is_some(),
            ),
        };
        if pool.free().is_none() {
            return Err(format!(
                "data registers up to R{dd}, {pp} program registers, {elements} matrix \
                 elements, the complex stack (when on) and the SOLVE or integration in \
                 progress (when there is one) do not fit in the pool"
            ));
        }
        let entries = v.returns.entries();
        check_iteration(
            entries,
            &v.program,
            "SOLVE",
            Return::Solver,
            v.solver.as_ref().map(|run| (run.in_program, run.entry)),
        )?;
        check_iteration(
            entries,
            &v.program,
            "integration",
            Return::Integrator,
            v.integrator.as_ref().map(|run| (run.in_program, run.entry)),
        )?;
        if !v.digits.matches(v.notation) {
            return Err(format!(
                "the integration digit count {} does not match the display format {} {}",
                v.digits.get(),
                v.notation.kind,
                v.notation.digits
            ));
        }
        let last_return = v.program.len() + 1;
        if let Some(line) = entries.iter().find_map(|r| match r {
            Return::Line(l) if *l == 0 || *l > last_return => Some(l),
            _ => None,
        }) {
            return Err(format!(
                "return line {line} is outside the program of {} lines",
                v.program.len()
            ));
        }
        if v.run != Run::Stopped && (v.program_mode || v.error.is_some()) {
            return Err(format!(
                "a program cannot be {:?} in program mode or with an error showing",
                v.run.state()
            ));
        }
        Ok(Calculator {
            stack: v.stack,
            memory: v.memory,
            matrices: v.matrices,
            flags: v.flags,
            parser: v.parser,
            entry: v.entry,
            notation: v.notation,
            radix_mark: v.radix_mark,
            angle: v.angle,
            error: v.error,
            rng: v.rng,
            program: v.program,
            program_mode: v.program_mode,
            overlay: v.overlay,
            run: v.run,
            returns: v.returns,
            solver: v.solver,
            integrator: v.integrator,
            digits: v.digits,
            held: None,
            internal_errors: InternalErrors::default(),
        })
    }
}

/// Checks that a SOLVE or ∫ in progress (`run` holds its `in_program` flag and entry line)
/// agrees with the markers on the return stack: exactly one marker if there is one and
/// none otherwise, a return line under it for a program line, and a label at the line
/// where the function starts.
#[cfg(feature = "serde")]
fn check_iteration(
    entries: &[Return],
    program: &Program,
    what: &str,
    marker: Return,
    run: Option<(bool, usize)>,
) -> Result<(), String> {
    let markers = entries.iter().filter(|r| **r == marker).count();
    if markers != usize::from(run.is_some()) {
        return Err(format!(
            "{markers} {what} markers on the return stack but a {what} is {}",
            if run.is_some() {
                "in progress"
            } else {
                "not in progress"
            }
        ));
    }
    if let Some((in_program, entry)) = run {
        let at = entries.iter().rposition(|r| *r == marker);
        let below = at
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| entries.get(i));
        if in_program && !matches!(below, Some(Return::Line(_))) {
            return Err(format!(
                "a {what} run as a program line needs its return line under the marker"
            ));
        }
        if !matches!(program.line(entry), Some(Op::Label(_))) {
            return Err(format!(
                "the {what} function starts at line {entry}, not a label"
            ));
        }
    }
    Ok(())
}

impl Calculator {
    /// Returns the whole program as text, in the [program text
    /// format](crate#program-text).
    ///
    /// An empty program gives only the header comment. [`Calculator::load_program`] reads
    /// the text back.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, RunState};
    ///
    /// // Key in LBL A, x², RTN in program mode.
    /// let mut calc = Calculator::new();
    /// calc.press_keys("g R/S f SST sqrt g sqrt g GSB g R/S")?;
    /// let text = calc.save_program();
    /// assert_eq!(
    ///     text,
    ///     "# HP-15C program: 3 lines, 3 bytes\n\
    ///      001-42,21,11  # LBL A\n\
    ///      002-   43 11  # x²\n\
    ///      003-   43 32  # RTN\n"
    /// );
    ///
    /// // Load it into another calculator and run it: 5 f A squares 5.
    /// let mut other = Calculator::new();
    /// other.load_program(&text)?;
    /// other.press_keys("5 f sqrt")?;
    /// while other.step(1000) != RunState::Stopped {}
    /// assert_eq!(other.display().text, "25.0000");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn save_program(&self) -> String {
        self.counting(|c| c.save_program_impl())
    }

    fn save_program_impl(&self) -> String {
        program_text::save(self.program.lines())
    }

    /// Replaces the program with the one in `text`, in the [program text
    /// format](crate#program-text).
    ///
    /// The current line becomes 000. A running or paused program stops, pending
    /// subroutine returns are cleared, and a SOLVE or ∫ in progress is dropped. A key
    /// held with [`Calculator::hold`] is let go without running the operation that
    /// waited for its release, so [`Calculator::is_held`] is `false` afterwards and
    /// [`Calculator::release`] does nothing. The stack, registers, flags, program mode
    /// and USER mode do not change.
    ///
    /// # Errors
    ///
    /// Returns a [`ProgramTextError`] for the first line of `text` that cannot be read,
    /// or where the program no longer fits in memory next to the data registers, the
    /// matrices and the imaginary stack. Nothing changes in that case.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Calculator;
    ///
    /// let mut calc = Calculator::new();
    /// // Line numbers and comments are optional.
    /// calc.load_program("43 11  # x²\n43 32")?;
    /// assert_eq!(calc.program_lines().len(), 2);
    ///
    /// let error = calc.load_program("43 11\n99").unwrap_err();
    /// assert_eq!(error.to_string(), "line 2: unknown keycode 99");
    /// // The first program is still there.
    /// assert_eq!(calc.program_lines().len(), 2);
    /// # Ok::<(), hp15c_core::ProgramTextError>(())
    /// ```
    pub fn load_program(&mut self, text: &str) -> Result<(), ProgramTextError> {
        self.counting_mut(|c| c.load_program_impl(text))
    }

    fn load_program_impl(&mut self, text: &str) -> Result<(), ProgramTextError> {
        // Loading drops a SOLVE or ∫ in progress, so its registers do not count.
        let pool = PoolUsage {
            iteration_registers: 0,
            ..self.pool()
        };
        let lines = program_text::load(text, pool)?;
        self.program.replace_lines(lines);
        if self.held.take().is_some() {
            self.overlay = Overlay::None;
        }
        self.clear_returns();
        if let Some(entry) = &mut self.entry {
            entry.set_from_program(false);
        }
        if self.run != Run::Stopped {
            self.stop();
        }
        Ok(())
    }
}
