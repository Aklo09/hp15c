//! Helpers shared by the integration tests.

#![allow(dead_code)]

use hp15c_core::{Calculator, Digit, Reg, RunState};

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
    let n = Digit::new(n).expect("register number 0..=9");
    let r = if dotted {
        Reg::dotted(n)
    } else {
        Reg::numbered(n)
    };
    calc.register(r).expect("register exists").to_f64()
}

/// Asserts both displayed parts of X in complex mode: the real part now, then the
/// imaginary part that `f (i)` shows until the next key. The `(i)` display is released
/// again by the key that follows, so X and the stacks are left as they were.
#[track_caller]
pub fn assert_parts(calc: &mut Calculator, re: &str, im: &str) {
    assert_eq!(calc.display().text, re, "real part");
    calc.press_keys("f COS")
        .unwrap_or_else(|e| panic!("cannot show the imaginary part: {e}"));
    assert_eq!(calc.display().text, im, "imaginary part");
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

/// The display text of program line `line` whose Handbook listing is `listing`
/// (`"44,40, 1"`, `"43 32"`, `"42,21,.2"`), cell by cell: the line number and `mark`, then
/// the keycodes right-aligned in 6 of the 10 digit cells. A `.n` field is a blank cell
/// with the point, then `n` (in a two-field line the joining blank is that cell); points
/// and commas take no cell. A two-field line that ends in one digit (`"44  1"`) shows
/// one blank between its fields (`44 1`), as the firmware does (measured on the HP-15C
/// ROM in a simulator, 2026-12-14).
pub fn shown_line(line: usize, mark: char, listing: &str) -> String {
    let listing = match listing.as_bytes() {
        [a, b, b' ', b' ', d] if a.is_ascii_digit() && b.is_ascii_digit() && d.is_ascii_digit() => {
            format!("{}{} {}", *a as char, *b as char, *d as char)
        }
        _ => listing.to_string(),
    };
    let mut codes = String::new();
    for c in listing.chars() {
        // After a space (a two-field line) the point sits on the joining blank cell.
        if c == '.' && !codes.ends_with(' ') {
            codes.push(' ');
        }
        codes.push(c);
    }
    let cells = codes.chars().filter(|c| !matches!(c, '.' | ',')).count();
    format!(
        "{line:03}{mark}{}{codes}",
        " ".repeat(6usize.saturating_sub(cells))
    )
}

/// Clears program memory and keys in a program in P/R mode, then returns to Run mode.
///
/// Each entry of `lines` is one program line: the keys that record it and its keycode
/// listing as the Handbook prints it (`"44,40, 1"`, `"43 32"`). After each line the
/// display must show the line number, a dash and the listing right-aligned in the
/// 6 remaining cells (see [`shown_line`]), so the line numbers and listings are checked
/// as the program is keyed in.
///
/// A listing that starts with `u` (`"u44 13"`) is a USER-mode line: its keys must turn
/// USER mode on and off themselves (`"f RCL STO 10x f RCL"`), and the display must show
/// `u` in place of the dash.
#[track_caller]
pub fn key_in_program(calc: &mut Calculator, lines: &[(&str, &str)]) {
    assert_display(calc, "g R/S", "000-");
    assert_display(calc, "f RDN", "000-");
    for (n, (keys, listing)) in lines.iter().enumerate() {
        let expected = match listing.strip_prefix('u') {
            Some(rest) => shown_line(n + 1, 'u', rest),
            None => shown_line(n + 1, '-', listing),
        };
        assert_display(calc, keys, &expected);
    }
    calc.press_keys("g R/S")
        .unwrap_or_else(|e| panic!("cannot leave P/R mode: {e}"));
    assert!(!calc.display().annunciators.prgm);
}
