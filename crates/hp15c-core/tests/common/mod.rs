//! Helpers shared by the integration tests.

#![allow(dead_code)]

use hp15c_core::{Calculator, Reg};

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
