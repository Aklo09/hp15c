//! Timing for a front end: program frames, the `PSE` pause and the 3-second key hold.

use crate::exec::RunState;
use crate::{Calculator, Key};

/// How long X stays shown after a `PSE`, in seconds.
const PAUSE_SECS: f64 = 1.0;
/// How long a key is held before [`Calculator::hold_timeout`] is called, in seconds. An
/// HP-15C shows `null` for a held matrix element STO or RCL after about this long.
const HOLD_SECS: f64 = 3.0;

/// When a front end should call [`Driver::tick`] again, as [`Driver::tick`] returns it.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Driver, Wake};
///
/// let mut calc = Calculator::new();
/// let mut driver = Driver::default();
/// // Nothing runs and no key is held, so the front end can wait for input.
/// assert_eq!(driver.tick(&mut calc, 0.0), Wake::Idle);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wake {
    /// Nothing is running and no key is waiting for its timeout, so the front end can
    /// wait for input.
    Idle,
    /// A program is running: call again on the next frame.
    NextFrame,
    /// Call again at this time, on the clock given to [`Driver::tick`].
    ///
    /// A paused program resumes then, or a held key times out then, whichever comes
    /// first.
    At(f64),
}

/// Presses keys on a [`Calculator`] and does the timing that the calculator leaves to its
/// front end.
///
/// The driver runs a program a frame at a time, ends the one-second pause of `PSE`, and
/// tells the calculator when a key has been held for 3 seconds.
///
/// The driver has no clock and does not own the calculator. Every method that needs the
/// time takes it as `now`, in seconds from any clock that does not go backwards, and
/// every method except [`Driver::reset`] takes the calculator by `&mut`. A front end
/// creates one driver per calculator and calls [`Driver::reset`] when it replaces the
/// calculator.
///
/// A program runs up to [`Driver::OPS_PER_TICK`] instructions per [`Driver::tick`]. After
/// a `PSE` it stays paused until a second has passed. A key held for 3 seconds calls
/// [`Calculator::hold_timeout`] once.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Driver, Key, RunState, Wake};
///
/// let mut calc = Calculator::new();
/// let mut driver = Driver::default();
/// // LBL A, 1, PSE, 2, RTN.
/// calc.press_keys("g R/S f SST sqrt 1 f R/S 2 g GSB g R/S")?;
///
/// // f A starts the program. Each frame calls `tick` with the time in seconds.
/// driver.press(&mut calc, Key::F);
/// driver.press(&mut calc, Key::Sqrt);
/// assert_eq!(driver.tick(&mut calc, 10.0), Wake::At(11.0));
/// assert_eq!(calc.run_state(), RunState::Paused);
/// assert_eq!(calc.display().text, "1.0000");
///
/// // The pause lasts a second.
/// assert_eq!(driver.tick(&mut calc, 10.5), Wake::At(11.0));
/// assert_eq!(driver.tick(&mut calc, 11.0), Wake::Idle);
/// assert_eq!(calc.run_state(), RunState::Stopped);
/// assert_eq!(calc.display().text, "2.0000");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Debug, Default)]
pub struct Driver {
    /// When the current `PSE` pause ends.
    resume_at: Option<f64>,
    /// When the held key went down, until its timeout fires or it comes up.
    held_since: Option<f64>,
}

impl Driver {
    /// The most instructions that one [`Driver::tick`] runs while a program runs.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Driver;
    ///
    /// assert_eq!(Driver::OPS_PER_TICK, 500);
    /// ```
    pub const OPS_PER_TICK: usize = 500;

    /// Creates a driver with no pause and no key held, the same as [`Driver::default`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Wake};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::new();
    /// assert_eq!(driver.tick(&mut calc, 0.0), Wake::Idle);
    /// ```
    pub fn new() -> Driver {
        Driver::default()
    }

    /// Presses `key` as a whole keystroke, such as a typed character.
    ///
    /// It ends any key that is held, and stops a running or paused program. See
    /// [`Calculator::press`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Key};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::default();
    /// driver.press(&mut calc, Key::D7);
    /// assert_eq!(calc.display().text, "7");
    /// ```
    pub fn press(&mut self, calc: &mut Calculator, key: Key) {
        calc.press(key);
        self.resume_at = None;
        self.held_since = None;
    }

    /// Puts `key` down at time `now` and keeps it there until [`Driver::release`].
    ///
    /// It ends any key that was held, and stops a running or paused program. If the key
    /// only stops a program, the calculator does not hold it, and the driver does not
    /// time it. Otherwise the driver tells the calculator when the key has been down for
    /// 3 seconds, as [`Driver::tick`] describes. See [`Calculator::hold`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Key, Wake};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::default();
    /// // Make A a 1 × 1 matrix and set R0 and R1 to 1, then start 5 STO A.
    /// calc.press_keys("1 ENTER f SIN sqrt f CHS 1 5 STO")?;
    /// driver.hold(&mut calc, Key::Sqrt, 0.0);
    /// assert_eq!(calc.display().text, "A  1,1");
    ///
    /// // After 3 seconds the STO is cancelled.
    /// assert_eq!(driver.tick(&mut calc, 1.0), Wake::At(3.0));
    /// assert_eq!(driver.tick(&mut calc, 3.0), Wake::Idle);
    /// assert_eq!(calc.display().text, "null");
    /// driver.release(&mut calc);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn hold(&mut self, calc: &mut Calculator, key: Key, now: f64) {
        calc.hold(key);
        self.resume_at = None;
        self.held_since = calc.is_held().then_some(now);
    }

    /// Lets go of the held key. It does nothing when no key is held.
    ///
    /// A program that the key started goes on, and a pause keeps its original end. See
    /// [`Calculator::release`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Key, Wake};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::default();
    /// driver.hold(&mut calc, Key::D7, 0.0);
    /// assert_eq!(driver.tick(&mut calc, 1.0), Wake::At(3.0));
    /// // Once the key is up there is no timeout to wait for.
    /// driver.release(&mut calc);
    /// assert_eq!(driver.tick(&mut calc, 1.0), Wake::Idle);
    /// ```
    pub fn release(&mut self, calc: &mut Calculator) {
        calc.release();
        self.held_since = None;
    }

    /// Forgets the pause and the hold, without touching the calculator.
    ///
    /// Call it after replacing the calculator. Loading a program does not need it:
    /// [`Driver::tick`] forgets a hold that the calculator let go of, and ends a pause
    /// that the load stopped.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Key, Wake};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::default();
    /// driver.hold(&mut calc, Key::D7, 0.0);
    /// driver.reset();
    /// assert_eq!(driver.tick(&mut calc, 1.0), Wake::Idle);
    /// ```
    pub fn reset(&mut self) {
        self.resume_at = None;
        self.held_since = None;
    }

    /// Advances the calculator to time `now`; call it once per frame.
    ///
    /// First, if the calculator no longer holds the key that [`Driver::hold`] put down
    /// (see [`Calculator::is_held`]), it forgets that hold. Otherwise, if the key has
    /// been down for 3 seconds, it calls [`Calculator::hold_timeout`] once for that
    /// hold. Then, while a program runs, it executes up to [`Driver::OPS_PER_TICK`]
    /// instructions. On a `PSE` it leaves the program alone until one second after the pause
    /// began, then continues it. It does nothing to a calculator that is idle.
    ///
    /// Returns when to call again: [`Wake::NextFrame`] while a program runs, otherwise
    /// the earlier of the pause end and the hold's 3-second deadline as [`Wake::At`],
    /// otherwise [`Wake::Idle`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, Driver, Key, RunState, Wake};
    ///
    /// let mut calc = Calculator::new();
    /// let mut driver = Driver::default();
    /// // LBL A, GTO A: loops for ever.
    /// calc.press_keys("g R/S f SST sqrt GTO sqrt g R/S")?;
    /// driver.press(&mut calc, Key::F);
    /// driver.press(&mut calc, Key::Sqrt);
    /// // A program that runs gets another frame at once.
    /// assert_eq!(driver.tick(&mut calc, 0.0), Wake::NextFrame);
    /// assert_eq!(calc.run_state(), RunState::Running);
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn tick(&mut self, calc: &mut Calculator, now: f64) -> Wake {
        if !calc.is_held() {
            self.held_since = None;
        }
        if self
            .held_since
            .is_some_and(|since| now >= since + HOLD_SECS)
        {
            self.held_since = None;
            calc.hold_timeout();
        }
        let program = self.advance(calc, now);
        let deadline = self.held_since.map(|since| since + HOLD_SECS);
        match (program, deadline) {
            (Wake::NextFrame, _) => Wake::NextFrame,
            (Wake::At(t), Some(d)) => Wake::At(t.min(d)),
            (Wake::At(t), None) => Wake::At(t),
            (Wake::Idle, Some(d)) => Wake::At(d),
            (Wake::Idle, None) => Wake::Idle,
        }
    }

    /// Runs the program part of a tick: the instructions and the pause.
    fn advance(&mut self, calc: &mut Calculator, now: f64) -> Wake {
        let mut state = calc.run_state();
        if state == RunState::Paused {
            match self.resume_at {
                Some(t) if now < t => return Wake::At(t),
                Some(_) => {}
                None => {
                    let t = now + PAUSE_SECS;
                    self.resume_at = Some(t);
                    return Wake::At(t);
                }
            }
        }
        if state != RunState::Stopped {
            self.resume_at = None;
            state = calc.step(Driver::OPS_PER_TICK);
        }
        match state {
            RunState::Stopped => {
                self.resume_at = None;
                Wake::Idle
            }
            RunState::Running => Wake::NextFrame,
            RunState::Paused => {
                let t = now + PAUSE_SECS;
                self.resume_at = Some(t);
                Wake::At(t)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 3 matrix A with R0 = R1 = 1, USER mode on and 7 keyed in after STO.
    fn waiting_to_store() -> Calculator {
        let mut calc = Calculator::new();
        calc.press_keys("2 ENTER 3 f SIN sqrt 1 STO 0 1 STO 1 f RCL 7 STO")
            .unwrap();
        calc
    }

    /// LBL A, 1, PSE, 2, RTN, ready to start with f A.
    fn pausing_program() -> Calculator {
        let mut calc = Calculator::new();
        calc.press_keys("g R/S f SST sqrt 1 f R/S 2 g GSB g R/S")
            .unwrap();
        calc
    }

    #[test]
    fn program_runs_through_a_pause_on_a_fake_clock() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        calc.press_keys("f sqrt").unwrap();
        assert_eq!(calc.run_state(), RunState::Running);
        // The first tick runs up to the PSE.
        assert_eq!(driver.tick(&mut calc, 10.0), Wake::At(11.0));
        assert_eq!(calc.run_state(), RunState::Paused);
        assert_eq!(calc.display().text, "1.0000");
        // Nothing happens until a second has passed.
        assert_eq!(driver.tick(&mut calc, 10.5), Wake::At(11.0));
        assert_eq!(calc.run_state(), RunState::Paused);
        // Then the program finishes.
        assert_eq!(driver.tick(&mut calc, 11.0), Wake::Idle);
        assert_eq!(calc.run_state(), RunState::Stopped);
        assert_eq!(calc.display().text, "2.0000");
        assert_eq!(driver.tick(&mut calc, 12.0), Wake::Idle);
    }

    #[test]
    fn a_running_program_wakes_on_the_next_frame() {
        let mut calc = Calculator::new();
        let mut driver = Driver::default();
        // LBL A, GTO A: loops for ever.
        calc.press_keys("g R/S f SST sqrt GTO sqrt g R/S f sqrt")
            .unwrap();
        assert_eq!(driver.tick(&mut calc, 0.0), Wake::NextFrame);
        assert_eq!(driver.tick(&mut calc, 1.0), Wake::NextFrame);
        assert_eq!(calc.run_state(), RunState::Running);
    }

    #[test]
    fn a_held_key_that_only_stops_a_program_has_no_timeout() {
        let mut calc = Calculator::new();
        let mut driver = Driver::default();
        // LBL A, GTO A: loops for ever.
        calc.press_keys("g R/S f SST sqrt GTO sqrt g R/S f sqrt")
            .unwrap();
        assert_eq!(driver.tick(&mut calc, 0.0), Wake::NextFrame);
        driver.hold(&mut calc, Key::D5, 0.0);
        assert!(!calc.is_held());
        assert_eq!(driver.tick(&mut calc, 1.0), Wake::Idle);
    }

    #[test]
    fn loading_a_program_ends_the_hold_without_a_reset() {
        let mut calc = Calculator::new();
        let mut driver = Driver::default();
        calc.load_program("7\n8").unwrap();
        driver.hold(&mut calc, Key::Sst, 0.0);
        assert_eq!(driver.tick(&mut calc, 1.0), Wake::At(3.0));
        calc.load_program("43 11").unwrap();
        assert_eq!(driver.tick(&mut calc, 2.0), Wake::Idle);
        assert_eq!(driver.tick(&mut calc, 5.0), Wake::Idle);
    }

    #[test]
    fn a_key_stops_a_paused_program() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        calc.press_keys("f sqrt").unwrap();
        assert_eq!(driver.tick(&mut calc, 0.0), Wake::At(1.0));
        driver.press(&mut calc, Key::Add);
        assert_eq!(calc.run_state(), RunState::Stopped);
        assert_eq!(driver.tick(&mut calc, 5.0), Wake::Idle);
    }

    #[test]
    fn releasing_the_key_that_started_a_program_keeps_the_pause_end() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        driver.press(&mut calc, Key::F);
        driver.hold(&mut calc, Key::Sqrt, 9.0);
        assert_eq!(calc.run_state(), RunState::Running);
        assert_eq!(driver.tick(&mut calc, 10.0), Wake::At(11.0));
        assert_eq!(calc.run_state(), RunState::Paused);
        // Letting go half-way through the pause does not start it again.
        driver.release(&mut calc);
        assert_eq!(driver.tick(&mut calc, 10.5), Wake::At(11.0));
        assert_eq!(driver.tick(&mut calc, 11.0), Wake::Idle);
        assert_eq!(calc.display().text, "2.0000");
    }

    #[test]
    fn a_new_key_forgets_the_pause_deadline() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        calc.press_keys("f sqrt").unwrap();
        assert_eq!(driver.tick(&mut calc, 0.0), Wake::At(1.0));
        driver.hold(&mut calc, Key::D5, 0.5);
        assert_eq!(calc.run_state(), RunState::Stopped);
        // Start the program again: its pause is timed from the new tick.
        driver.release(&mut calc);
        calc.press_keys("f sqrt").unwrap();
        assert_eq!(driver.tick(&mut calc, 7.0), Wake::At(8.0));
    }

    #[test]
    fn reset_forgets_the_pause_and_the_hold() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        calc.press_keys("f sqrt").unwrap();
        assert_eq!(driver.tick(&mut calc, 0.0), Wake::At(1.0));
        driver.reset();
        // The pause is timed afresh.
        assert_eq!(driver.tick(&mut calc, 0.5), Wake::At(1.5));

        let mut calc = waiting_to_store();
        driver.hold(&mut calc, Key::Sqrt, 0.0);
        driver.reset();
        assert_eq!(driver.tick(&mut calc, 9.0), Wake::Idle);
        assert_eq!(calc.display().text, "A  1,1");
    }

    #[test]
    fn a_held_matrix_letter_shows_the_element_and_stores_on_release() {
        let mut calc = waiting_to_store();
        let mut driver = Driver::default();
        driver.hold(&mut calc, Key::Sqrt, 1.0);
        assert_eq!(calc.display().text, "A  1,1");
        assert_eq!(driver.tick(&mut calc, 2.0), Wake::At(4.0));
        driver.release(&mut calc);
        assert!(!calc.is_held());
        assert_eq!(calc.display().text, "7.0000");
        assert_eq!(driver.tick(&mut calc, 10.0), Wake::Idle);
    }

    #[test]
    fn the_timeout_fires_once_after_three_seconds() {
        let mut calc = waiting_to_store();
        let mut driver = Driver::default();
        driver.hold(&mut calc, Key::Sqrt, 1.0);
        assert_eq!(driver.tick(&mut calc, 3.9), Wake::At(4.0));
        assert_eq!(calc.display().text, "A  1,1");
        assert_eq!(driver.tick(&mut calc, 4.0), Wake::Idle);
        assert_eq!(calc.display().text, "null");
        assert_eq!(driver.tick(&mut calc, 5.0), Wake::Idle);
        driver.release(&mut calc);
        assert_eq!(calc.display().text, "7.0000");
    }

    #[test]
    fn releasing_or_pressing_before_the_timeout_cancels_it() {
        let mut calc = waiting_to_store();
        let mut driver = Driver::default();
        driver.hold(&mut calc, Key::Backspace, 0.0);
        driver.press(&mut calc, Key::D5);
        assert!(!calc.is_held());
        assert_eq!(driver.tick(&mut calc, 9.0), Wake::Idle);

        let mut calc = waiting_to_store();
        driver.hold(&mut calc, Key::Sqrt, 0.0);
        driver.release(&mut calc);
        assert_eq!(driver.tick(&mut calc, 9.0), Wake::Idle);
        assert_eq!(calc.display().text, "7.0000");
    }

    #[test]
    fn the_wake_is_the_earlier_of_the_pause_and_the_hold_deadline() {
        let mut calc = pausing_program();
        let mut driver = Driver::default();
        driver.press(&mut calc, Key::F);
        // The key that starts the program stays down, so its 3-second deadline is 3.0.
        driver.hold(&mut calc, Key::Sqrt, 0.0);
        // The pause ends at 1.5, before the deadline.
        assert_eq!(driver.tick(&mut calc, 0.5), Wake::At(1.5));

        let mut calc = pausing_program();
        let mut driver = Driver::default();
        driver.press(&mut calc, Key::F);
        driver.hold(&mut calc, Key::Sqrt, 0.0);
        // The program pauses at 2.5 and would resume at 3.5; the deadline comes first.
        assert_eq!(driver.tick(&mut calc, 2.5), Wake::At(3.0));
        // The timeout fires at 3.0 and the wake falls back to the pause end.
        assert_eq!(driver.tick(&mut calc, 3.0), Wake::At(3.5));
        assert_eq!(driver.tick(&mut calc, 3.5), Wake::Idle);
    }
}
