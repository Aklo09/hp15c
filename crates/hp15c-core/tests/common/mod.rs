//! Helpers shared by the integration tests.

#![allow(dead_code)]

use hp15c_core::{
    Calculator, Digit, MatrixName, Real, Reg, RunState, StackRegister, StorageRegister, Value,
};

/// A program as `(keys, listing)` lines, the form [`key_in_program`] takes.
pub type Lines<'a> = &'a [(&'a str, &'a str)];

/// Reads stack registers and I as numbers, the way the tests state their expected values.
///
/// # Panics
///
/// Each method panics, naming the register, if it holds a matrix descriptor. A test that
/// expects a descriptor reads it with [`Calculator::stack`] or [`Calculator::register`].
pub trait Numbers {
    /// X as a number.
    fn x(&self) -> Real;
    /// Y as a number.
    fn y(&self) -> Real;
    /// Z as a number.
    fn z(&self) -> Real;
    /// T as a number.
    fn t(&self) -> Real;
    /// LASTx as a number.
    fn last_x(&self) -> Real;
    /// The index register I as a number.
    fn index_register(&self) -> Real;
}

/// The number in `value`, or a panic naming `what` if it is a matrix descriptor.
#[track_caller]
fn number_of(value: Value, what: impl std::fmt::Display) -> Real {
    match value {
        Value::Number(n) => n,
        Value::Matrix(name) => panic!("{what} holds the matrix descriptor {name:?}, not a number"),
    }
}

impl Numbers for Calculator {
    #[track_caller]
    fn x(&self) -> Real {
        number_of(self.stack(StackRegister::X), StackRegister::X)
    }

    #[track_caller]
    fn y(&self) -> Real {
        number_of(self.stack(StackRegister::Y), StackRegister::Y)
    }

    #[track_caller]
    fn z(&self) -> Real {
        number_of(self.stack(StackRegister::Z), StackRegister::Z)
    }

    #[track_caller]
    fn t(&self) -> Real {
        number_of(self.stack(StackRegister::T), StackRegister::T)
    }

    #[track_caller]
    fn last_x(&self) -> Real {
        number_of(self.stack(StackRegister::LastX), StackRegister::LastX)
    }

    #[track_caller]
    fn index_register(&self) -> Real {
        number_of(self.register(Reg::I).expect("I always exists"), Reg::I)
    }
}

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
    assert_eq!(stack_f64(calc), expected, "stack [x, y, z, t]");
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
    number_of(calc.register(r).expect("register exists"), r).to_f64()
}

/// The storage register with indirect number `n`.
///
/// # Panics
///
/// Panics if `n` is above 65.
#[track_caller]
pub fn storage(n: u8) -> StorageRegister {
    StorageRegister::new(n).expect("register number is at most 65")
}

/// The value of data register `n` in indirect numbering (0 to 9 are R0 to R9, 10 to 19 are
/// R.0 to R.9, 20 and up are R20 and up) as an `f64`.
#[track_caller]
pub fn indirect(calc: &Calculator, n: u8) -> f64 {
    let register = storage(n);
    let value = calc.register(register).expect("register exists");
    number_of(value, register).to_f64()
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

/// Lines one call to `step` may run. With [`MAX_CALLS`] it limits a run to 1,000,000
/// lines.
const LINES_PER_CALL: usize = 1_000;
/// How many calls to `step` the run helpers make at most.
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

/// Returns a new calculator after pressing `keys`.
///
/// # Panics
///
/// Panics, naming the key sequence, if a key name in `keys` is unknown.
#[track_caller]
pub fn after(keys: &str) -> Calculator {
    let mut calc = Calculator::new();
    press(&mut calc, keys);
    calc
}

/// Presses `keys` on `calc`.
///
/// # Panics
///
/// Panics, naming the key sequence, if a key name in `keys` is unknown.
#[track_caller]
pub fn press(calc: &mut Calculator, keys: &str) {
    calc.press_keys(keys)
        .unwrap_or_else(|e| panic!("bad key sequence `{keys}`: {e}"));
}

/// Returns a new calculator with the program `lines` keyed in.
///
/// Each line's listing is checked as it is keyed in, as [`key_in_program`] does.
#[track_caller]
pub fn program(lines: Lines) -> Calculator {
    let mut calc = Calculator::new();
    key_in_program(&mut calc, lines);
    calc
}

/// Returns a new calculator with the routines `parts` keyed in as one program.
///
/// The routines are joined in order, and each line is checked as [`program`] does.
#[track_caller]
pub fn programs(parts: &[Lines]) -> Calculator {
    let lines: Vec<(&str, &str)> = parts.iter().flat_map(|p| p.iter().copied()).collect();
    program(&lines)
}

/// Asserts that `actual` is within `tolerance` of `expected`, naming `what` otherwise.
#[track_caller]
pub fn assert_close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} is not within {tolerance} of {expected}"
    );
}

/// Returns X, Y, Z and T as `f64`, in that order.
///
/// # Panics
///
/// Panics if one of them holds a matrix descriptor.
#[track_caller]
pub fn stack_f64(calc: &Calculator) -> [f64; 4] {
    [
        calc.x().to_f64(),
        calc.y().to_f64(),
        calc.z().to_f64(),
        calc.t().to_f64(),
    ]
}

/// Returns X, Y, Z and T as values, which may be matrix descriptors.
pub fn stack_values(calc: &Calculator) -> [Value; 4] {
    [
        calc.stack(StackRegister::X),
        calc.stack(StackRegister::Y),
        calc.stack(StackRegister::Z),
        calc.stack(StackRegister::T),
    ]
}

/// Returns the imaginary stack as `f64`, in the order `[x, y, z, t, last_x]`.
///
/// # Panics
///
/// Panics if complex mode is off.
#[track_caller]
pub fn imaginary_f64(calc: &Calculator) -> [f64; 5] {
    let i = calc.imaginary_stack().expect("complex mode is on");
    [
        i.x().to_f64(),
        i.y().to_f64(),
        i.z().to_f64(),
        i.t().to_f64(),
        i.last_x().to_f64(),
    ]
}

/// Returns the elements of matrix `name` as `f64`, in row order.
pub fn elements(calc: &Calculator, name: MatrixName) -> Vec<f64> {
    calc.matrix(name)
        .elements()
        .iter()
        .map(|e| e.to_f64())
        .collect()
}

/// Asserts that matrix `name` holds exactly `expected`, in row order.
#[track_caller]
pub fn assert_elements_exact(calc: &Calculator, name: MatrixName, expected: &[f64]) {
    assert_eq!(elements(calc, name), expected, "matrix {name}");
}

/// Asserts that matrix `name` has the elements `expected`, each within a relative 1E-9.
///
/// The Handbook shows 4 or fewer decimals, so its values are checked with this margin
/// rather than exactly.
#[track_caller]
pub fn assert_elements_close(calc: &Calculator, name: MatrixName, expected: &[f64]) {
    let actual = elements(calc, name);
    assert_eq!(actual.len(), expected.len(), "{name}: {actual:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= e.abs() * 1e-9 + 1e-300,
            "{name}: {actual:?} against {expected:?}"
        );
    }
}

/// Returns the keys that key in the number `text`.
///
/// `text` may have digits, a decimal point, a leading `-` and an exponent such as `1E-10`.
pub fn number_keys(text: &str) -> String {
    let (mantissa, exponent) = match text.split_once('E') {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let negative = mantissa.starts_with('-');
    let spell = |t: &str| {
        t.chars()
            .filter(|c| *c != '-')
            .map(String::from)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut keys = spell(mantissa);
    if negative {
        keys += " CHS";
    }
    if let Some(e) = exponent {
        keys += " EEX";
        if e.starts_with('-') {
            keys += " CHS";
        }
        keys += &format!(" {}", spell(e));
    }
    keys
}

/// Presses `keys`, runs the program to its end and asserts the display.
#[track_caller]
pub fn assert_display_after_run(calc: &mut Calculator, keys: &str, expected: &str) {
    press(calc, keys);
    run_to_stop(calc);
    assert_eq!(calc.display().text, expected, "after running `{keys}`");
}

/// Presses `keys`, runs the program to its end and returns the display.
#[track_caller]
pub fn run_keys(calc: &mut Calculator, keys: &str) -> String {
    press(calc, keys);
    run_to_stop(calc);
    calc.display().text
}

/// Spaces out the digits of every number in `keys` (`"4.2725"` becomes `"4 . 2 7 2 5"`),
/// so that the Handbook's keystrokes can be written as printed.
pub fn expand(keys: &str) -> String {
    keys.split_whitespace()
        .map(|word| {
            if word.len() > 1 && word.chars().all(|ch| ch.is_ascii_digit() || ch == '.') {
                word.chars().map(String::from).collect::<Vec<_>>().join(" ")
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Like [`run_keys`] for keys written as the Handbook prints them (see [`expand`]); it also
/// asserts that the program has stopped.
#[track_caller]
pub fn run_expanded(calc: &mut Calculator, keys: &str) -> String {
    press(calc, &expand(keys));
    run_to_stop(calc);
    assert_eq!(calc.run_state(), RunState::Stopped);
    calc.display().text
}

/// Like [`run_expanded`], and an `R/S` key waits for the program that the keys before it
/// started, so that it continues a halted one.
#[track_caller]
pub fn run_expanded_through_halts(calc: &mut Calculator, keys: &str) -> String {
    for word in expand(keys).split_whitespace() {
        // An R/S that continues a program waits until the program has halted.
        if word == "R/S" {
            run_to_stop(calc);
        }
        calc.press_keys(word)
            .unwrap_or_else(|e| panic!("bad key `{word}` in `{keys}`: {e}"));
    }
    run_to_stop(calc);
    assert_eq!(calc.run_state(), RunState::Stopped);
    calc.display().text
}

/// Presses `keys` written as the Handbook prints them (see [`expand`]) and returns the
/// display, for steps that run no program.
#[track_caller]
pub fn press_expanded(calc: &mut Calculator, keys: &str) -> String {
    press(calc, &expand(keys));
    calc.display().text
}

/// Presses `keys` and asserts that an error was shown, then clears it.
#[track_caller]
pub fn assert_error(calc: &mut Calculator, keys: &str, error: u8) {
    assert_display(calc, keys, &format!(" Error {error:>2}"));
    // The next key only clears the error.
    calc.press_keys("ENTER").unwrap();
}

/// Like [`assert_error`] for keys that enter no digits, and checks that X, Y, Z and T are
/// unchanged.
#[track_caller]
pub fn assert_error_keeps_stack(calc: &mut Calculator, keys: &str, error: u8) {
    let stack = [calc.x(), calc.y(), calc.z(), calc.t()];
    assert_display(calc, keys, &format!(" Error {error:>2}"));
    assert_eq!(
        [calc.x(), calc.y(), calc.z(), calc.t()],
        stack,
        "after `{keys}`"
    );
    calc.press_keys("ENTER").unwrap();
}

/// Asserts that the display shows `Error n` and clears it with a key that is not executed.
#[track_caller]
pub fn clear_error(calc: &mut Calculator, error: u8) {
    assert_eq!(calc.display().text, format!(" Error {error:>2}"));
    calc.press_keys("ENTER").unwrap();
}

/// Returns, as text, everything a failed operation must leave alone.
///
/// That is the stack, LASTx, the highest data register that `DIM (i)` set, the storage
/// registers, I, the matrices and the result matrix.
pub fn full_snapshot(calc: &Calculator) -> String {
    let mut s = format!(
        "{:?} {:?} I={:?} result={:?} dd={}",
        stack_values(calc),
        calc.stack(StackRegister::LastX),
        calc.register(Reg::I).unwrap(),
        calc.result_matrix(),
        calc.highest_register(),
    );
    for n in 0..=calc.highest_register() {
        s += &format!(" {:?}", calc.register(storage(n)));
    }
    for name in MatrixName::ALL {
        let m = calc.matrix(name);
        s += &format!(
            " {name}{:?}",
            (m.rows(), m.cols(), m.is_lu(), m.pivots(), m.elements())
        );
    }
    s
}

/// Presses `keys`, which must end in `Error n`, and checks that nothing in
/// [`full_snapshot`] changed. The next key (ON) only clears the error.
#[track_caller]
pub fn assert_fails_unchanged(calc: &mut Calculator, keys: &str, n: u8) {
    let before = full_snapshot(calc);
    assert_display(calc, keys, &format!(" Error {n:>2}"));
    calc.press_keys("ON").unwrap();
    assert_eq!(
        full_snapshot(calc),
        before,
        "after the failed keys `{keys}`"
    );
}
