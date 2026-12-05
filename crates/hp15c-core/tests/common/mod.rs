//! Helpers shared by the integration tests.

#![allow(dead_code)]

use hp15c_core::{Calculator, Reg, RunState};

/// Presses `keys` on `calc` and asserts that the display then shows `expected`.
#[track_caller]
pub fn assert_display(calc: &mut Calculator, keys: &str, expected: &str) {
    calc.press_keys(keys)
        .unwrap_or_else(|e| panic!("bad key sequence `{keys}`: {e}"));
    assert_eq!(calc.display().text, expected, "after keys `{keys}`");
}

/// Runs each `(keys, expected display)` case on a fresh calculator.
#[track_caller]
pub fn run_table(cases: &[(&str, &str)]) {
    for (keys, expected) in cases {
        let mut calc = Calculator::new();
        assert_display(&mut calc, keys, expected);
    }
}

/// Asserts the values of X, Y, Z and T (in that order).
#[track_caller]
pub fn assert_stack(calc: &Calculator, expected: [f64; 4]) {
    let actual = [
        calc.x().to_f64(),
        calc.y().to_f64(),
        calc.z().to_f64(),
        calc.t().to_f64(),
    ];
    assert_eq!(actual, expected, "stack [x, y, z, t]");
}

/// The value of register `Rn` (`dotted` false) or `R.n` (`dotted` true) as an `f64`.
#[track_caller]
pub fn reg(calc: &Calculator, n: u8, dotted: bool) -> f64 {
    let r = if dotted {
        Reg::dotted(n)
    } else {
        Reg::numbered(n)
    }
    .expect("register number 0..=9");
    calc.register(r).expect("register exists").to_f64()
}

/// Lines one call to `step` may run, and how many calls the run helpers allow: together
/// 1,000,000 lines.
const LINES_PER_CALL: usize = 1_000;
const MAX_CALLS: usize = 1_000;

/// Steps a running program to the end, treating every pause as "continue", and returns
/// the display text at each pause.
///
/// # Panics
///
/// Panics if the program is still running after 1,000,000 lines, so an endless program
/// fails the test instead of hanging it.
#[track_caller]
pub fn run_pauses(calc: &mut Calculator) -> Vec<String> {
    let mut pauses = Vec::new();
    for _ in 0..MAX_CALLS {
        match calc.step(LINES_PER_CALL) {
            RunState::Stopped => return pauses,
            RunState::Paused => pauses.push(calc.display().text),
            RunState::Running => {}
        }
    }
    panic!(
        "the program was still running after {} lines",
        LINES_PER_CALL * MAX_CALLS
    );
}

/// Steps a running program until it stops, continuing through pauses.
///
/// # Panics
///
/// Panics after 1,000,000 lines, like [`run_pauses`].
#[track_caller]
pub fn run_to_stop(calc: &mut Calculator) {
    run_pauses(calc);
}
