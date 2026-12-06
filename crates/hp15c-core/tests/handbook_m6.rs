//! SOLVE (`f ÷` label): the examples of Section 13 and Appendix D of the HP-15C Owner's
//! Handbook, and the rules of running SOLVE from the keyboard and from a program. Page
//! numbers are the printed ones.
//!
//! The root search is not the HP-15C's own, so the tests assert what the Handbook promises
//! of a result (the root to the digits shown, f(root) shown as zero, Error 8 and the
//! kind of place it stops at) and not the path of the estimates.

mod common;

use common::{assert_display, key_in_program, run_to_stop};
use hp15c_core::{Calculator, Op, RunState};

type Lines<'a> = &'a [(&'a str, &'a str)];

/// Joins routines into one program listing.
fn program<'a>(parts: &[Lines<'a>]) -> Vec<(&'a str, &'a str)> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// A calculator with the program keyed in, its listing checked.
fn with(parts: &[Lines]) -> Calculator {
    let mut c = Calculator::new();
    key_in_program(&mut c, &program(parts));
    c
}

/// Presses `keys`, runs the program to its end and returns the display.
#[track_caller]
fn run(c: &mut Calculator, keys: &str) -> String {
    c.press_keys(keys)
        .unwrap_or_else(|e| panic!("bad key sequence `{keys}`: {e}"));
    run_to_stop(c);
    c.display().text
}

/// Runs the program that `keys` start to its end one line at a time and returns how many
/// times the function at line `entry` was started (the lines at its label count once per
/// run).
#[track_caller]
fn count_runs(c: &mut Calculator, keys: &str, entry: usize) -> usize {
    c.press_keys(keys).unwrap();
    let mut runs = usize::from(c.current_line() == entry);
    for _ in 0..1_000_000 {
        if c.step(1) == RunState::Stopped {
            return runs;
        }
        runs += usize::from(c.current_line() == entry);
    }
    panic!("the program did not stop");
}

/// Clears an error display with a key that is not executed.
#[track_caller]
fn clear_error(c: &mut Calculator, error: u8) {
    assert_eq!(c.display().text, format!("Error {error}"));
    c.press_keys("ENTER").unwrap();
}

#[track_caller]
fn assert_close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} is not within {tolerance} of {expected}"
    );
}

/// Pages 181-183: x² − 3x − 10 as (x − 3)x − 10, the routine at label 0.
const QUADRATIC: Lines = &[
    ("f SST 0", "42,21, 0"),
    ("3", "3"),
    ("-", "30"),
    ("*", "20"),
    ("1", "1"),
    ("0", "0"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// Page 184-185: the height of the ridget, 5000(1 − e^(−t/20)) − 200t, at label A.
const RIDGET: Lines = &[
    ("f SST sqrt", "42,21,11"),
    ("2", "2"),
    ("0", "0"),
    ("/", "10"),
    ("CHS", "16"),
    ("ex", "12"),
    ("CHS", "16"),
    ("1", "1"),
    ("+", "40"),
    ("5", "5"),
    ("0", "0"),
    ("0", "0"),
    ("0", "0"),
    ("*", "20"),
    ("x<>y", "34"),
    ("2", "2"),
    ("0", "0"),
    ("0", "0"),
    ("*", "20"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// Page 186: |x| + 1 at label 1.
const ABSOLUTE_PLUS_ONE: Lines = &[
    ("f SST 1", "42,21, 1"),
    ("g CHS", "43 16"),
    ("1", "1"),
    ("+", "40"),
    ("g GSB", "43 32"),
];

/// Pages 189-190: the box, 4((x − 6)x + 8)x − 7.5, at label 3.
const BOX: Lines = &[
    ("f SST 3", "42,21, 3"),
    ("6", "6"),
    ("-", "30"),
    ("*", "20"),
    ("8", "8"),
    ("+", "40"),
    ("*", "20"),
    ("4", "4"),
    ("*", "20"),
    ("7", "7"),
    (".", "48"),
    ("5", "5"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// Reads X, Y, Z and T as numbers.
fn stack(c: &Calculator) -> [f64; 4] {
    [
        c.x().to_f64(),
        c.y().to_f64(),
        c.z().to_f64(),
        c.t().to_f64(),
    ]
}

/// Pages 181-183: the two roots of x² − 3x − 10, with the previous estimate in Y and
/// f(root) in Z.
#[test]
fn quadratic_roots_p183() {
    let mut c = with(&[QUADRATIC]);
    assert_eq!(run(&mut c, "0 ENTER 1 0 f / 0"), "5.0000");
    assert_eq!(c.x().to_f64(), 5.0);
    assert_eq!(c.display().text, "5.0000");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The previous estimate is near the root and f(root) is zero.
    assert_eq!(c.y(), c.x());
    assert_eq!(c.z().to_f64(), 0.0);
    // Y and Z as the Handbook reads them with R↓.
    assert_display(&mut c, "RDN", "5.0000");
    assert_display(&mut c, "RDN", "0.0000");
    // The second root, from 0 and -10.
    assert_eq!(run(&mut c, "0 ENTER 1 0 CHS f / 0"), "-2.0000");
    assert_eq!(c.x().to_f64(), -2.0);
    assert_eq!(c.y(), c.x());
    assert_eq!(c.z().to_f64(), 0.0);
    assert_display(&mut c, "RDN", "-2.0000");
    assert_display(&mut c, "RDN", "0.0000");
}

/// Pages 184-185: the ridget hits the ground after 9.2843 seconds.
#[test]
fn ridget_lands_p185() {
    let mut c = with(&[RIDGET]);
    assert_eq!(run(&mut c, "5 ENTER 6 f / sqrt"), "9.2843");
    assert_close(c.z().to_f64(), 0.0, 5e-5, "Z");
    assert_close(c.y().to_f64(), 9.2843, 5e-5, "Y");
}

/// Page 186-187: |x| + 1 = 0 has no root; the display is Error 8 and the next key clears
/// it, showing the best estimate near 0.
#[test]
fn no_root_is_error_8_p187() {
    let mut c = with(&[ABSOLUTE_PLUS_ONE]);
    assert_eq!(run(&mut c, "1 ENTER 1 CHS f / 1"), "Error 8");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The stack is set as for a root: X the estimate with the smallest |f|.
    assert_close(c.x().to_f64(), 0.0, 1e-4, "X");
    assert_close(c.z().to_f64(), 1.0, 1e-8, "Z");
    c.press_keys("-").unwrap();
    // Every x within 5E-10 of 0 gives f = 1, and the first one sampled is 0.
    assert_eq!(c.x().to_f64(), 0.0);
    assert_eq!(c.display().text, "0.0000");
    assert_close(c.z().to_f64(), 1.0, 1e-8, "Z after clearing");
}

/// Pages 189-191: the box. The routine is the same for the three searches.
#[test]
fn box_heights_pp190_191() {
    let mut c = with(&[BOX]);
    assert_eq!(run(&mut c, "1 ENTER 2 f / 3"), "1.5000");
    assert_close(c.y().to_f64(), 1.5, 5e-5, "Y");
    assert_close(c.z().to_f64(), 0.0, 5e-5, "Z");
    assert_eq!(run(&mut c, "3 ENTER 4 f / 3"), "4.2026");
    assert_eq!(run(&mut c, "0 ENTER 1 f / 3"), "0.2974");
}

/// x³ − 8 at label 4, with an R/S first so that a test can see the x of every run.
const CUBE_HALTING: Lines = &[
    ("f SST 4", "42,21, 4"),
    ("R/S", "31"),
    ("*", "20"),
    ("*", "20"),
    ("8", "8"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// Runs a SOLVE of `CUBE_HALTING`, collecting the x of each run it halts at, until the
/// search ends.
#[track_caller]
fn halted_xs(c: &mut Calculator, keys: &str) -> Vec<f64> {
    c.press_keys(keys).unwrap();
    let mut xs = Vec::new();
    loop {
        run_to_stop(c);
        if c.current_line() == 0 {
            return xs;
        }
        assert!(xs.len() < 600);
        xs.push(c.x().to_f64());
        c.press_keys("R/S").unwrap();
    }
}

/// Page 192: the first two runs are at the two estimates, Y first; with a single
/// estimate (X equal to Y) the second is one count in the 7th digit away, or 1E-7 for 0.
#[test]
fn estimates_and_the_single_estimate_rule_p192() {
    let mut c = with(&[CUBE_HALTING]);
    let xs = halted_xs(&mut c, "1 ENTER 3 f / 4");
    assert_eq!(&xs[..2], &[1.0, 3.0]);
    let xs = halted_xs(&mut c, "5 ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[5.0, 5.000001]);
    assert_eq!(c.display().text, "2.0000");
    let xs = halted_xs(&mut c, "0 ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[0.0, 1e-7]);
    assert_eq!(c.display().text, "2.0000");
    let xs = halted_xs(&mut c, "3 CHS ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[-3.0, -3.000001]);
    assert_eq!(c.display().text, "2.0000");
    assert_eq!(c.x().to_f64(), 2.0);
}

/// Pages 224-226: the time at which the ridget is 107 meters up, and the same with a
/// tolerance in the routine. The root of the tolerance version is anywhere the height is
/// within 0.5 meter of 107.
#[test]
fn ridget_height_with_a_tolerance_pp225_226() {
    let routine_b: Lines = &[
        ("f SST ex", "42,21,12"),
        ("GSB sqrt", "32 11"),
        ("1", "1"),
        ("0", "0"),
        ("7", "7"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[RIDGET, routine_b]);
    assert_eq!(run(&mut c, "0 ENTER 1 f / ex"), "4.1718");
    assert_close(c.z().to_f64(), 0.0, 5e-5, "Z");
    // Insert the tolerance lines after line 027, before the RTN.
    assert_display(&mut c, "g R/S", "000-");
    assert_display(&mut c, "GTO CHS 0 2 7", "027-      30");
    for (keys, shown) in [
        ("g CHS", "028-   43 16"),
        (".", "029-      48"),
        ("5", "030-       5"),
        ("g - 7", "031-43,30, 7"),
        ("g BSP", "032-   43 35"),
        ("g - 0", "033-43,30, 0"),
        ("g ENTER", "034-   43 36"),
    ] {
        assert_display(&mut c, keys, shown);
    }
    c.press_keys("g R/S").unwrap();
    c.press_keys("0 ENTER 1 f / ex").unwrap();
    run_to_stop(&mut c);
    let t = c.x().to_f64();
    assert_eq!(c.z().to_f64(), 0.0);
    // Evaluate the height at t with the routine at label A: it needs t in X and Y.
    assert_close(t, 4.0681, 0.3, "t");
    c.press_keys("ENTER GSB sqrt").unwrap();
    run_to_stop(&mut c);
    assert!((c.x().to_f64() - 107.0).abs() < 0.5, "h(t) = {}", c.x());
}

/// Pages 227-229: the shear stress has a jump at 10, which counts as a root with a large
/// f(x) in Z; the other estimates find the root at 3.1358.
#[test]
fn discontinuity_is_a_root_pp227_229() {
    let shear: Lines = &[
        ("f SST 2", "42,21, 2"),
        ("1", "1"),
        ("0", "0"),
        ("g /", "43 10"),
        ("GTO 9", "22  9"),
        ("g BSP", "43 35"),
        ("3", "3"),
        ("*", "20"),
        ("4", "4"),
        ("5", "5"),
        ("-", "30"),
        ("*", "20"),
        ("*", "20"),
        ("3", "3"),
        ("5", "5"),
        ("0", "0"),
        ("+", "40"),
        ("g GSB", "43 32"),
        ("f SST 9", "42,21, 9"),
        ("EEX", "26"),
        ("3", "3"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[shear]);
    assert_eq!(run(&mut c, "7 ENTER 1 4 f / 2"), "10.0000");
    assert_eq!(c.x().to_f64(), 10.0);
    assert_eq!(c.z().to_f64(), 1000.0);
    assert_display(&mut c, "RDN RDN", "1,000.0000");
    assert_eq!(run(&mut c, "0 ENTER 7 f / 2"), "3.1358");
    assert_close(c.z().to_f64(), 0.0, 1e-5, "Z");
}

/// Pages 223-224: the search ends in Error 8 for |x² − 5| from any estimates, because no
/// 10-digit number gives zero or a change of sign.
#[test]
fn absolute_value_of_a_square_p223() {
    let routine: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("g sqrt", "43 11"),
        ("5", "5"),
        ("-", "30"),
        ("g CHS", "43 16"),
        ("g GSB", "43 32"),
    ];
    for estimates in [
        "0 ENTER 1",
        "2 ENTER 3",
        "1 0 CHS ENTER 5",
        "2 ENTER 2 . 3",
        "1 ENTER ENTER",
    ] {
        let mut c = with(&[routine]);
        assert_eq!(
            run(&mut c, &format!("{estimates} f / 1")),
            "Error 8",
            "{estimates}"
        );
        // The best estimate is near the square root of 5.
        assert_close(c.x().to_f64().abs(), 5f64.sqrt(), 1e-4, estimates);
    }
}

/// A smooth nonzero minimum of |f| ends in Error 8 by itself, without sampling any x twice:
/// sin x + 1.001 (radians) has minima of 0.001, and the search must not wander until the
/// cap (the Handbook, p. 187: "numerous samples indicate that the magnitude of the
/// function appears to have a nonzero minimum").
#[test]
fn a_nonzero_minimum_ends_in_error_8_p187() {
    let routine: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("SIN", "23"),
        ("1", "1"),
        (".", "48"),
        ("0", "0"),
        ("0", "0"),
        ("1", "1"),
        ("+", "40"),
        ("g GSB", "43 32"),
    ];
    for estimates in ["1 ENTER 2", "0 ENTER 1", "4 ENTER 5"] {
        let mut c = with(&[routine]);
        c.press_keys("g 8").unwrap();
        let runs = count_runs(&mut c, &format!("{estimates} f / 0"), 1);
        assert_eq!(c.display().text, "Error 8", "{estimates}");
        assert!(runs < 60, "{estimates}: {runs} runs");
        assert_close(c.z().to_f64(), 0.001, 1e-8, estimates);
    }
}

/// Page 223: when the function underflows to zero, that is the root found. The Handbook's
/// X depends on its search; what holds is f(X) = 0.
#[test]
fn underflow_ends_with_f_zero_p223() {
    let fourth: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("g sqrt", "43 11"),
        ("g sqrt", "43 11"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[fourth]);
    let runs = count_runs(&mut c, "1 ENTER 2 f / 1", 1);
    assert!(runs <= 150, "{runs} runs of the function");
    assert_ne!(c.display().text, "Error 8");
    assert_eq!(c.z().to_f64(), 0.0);
    assert!(c.x().to_f64().abs() < 1e-24, "X = {}", c.x());

    let inverse_square: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("g sqrt", "43 11"),
        ("1/x", "15"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[inverse_square]);
    let runs = count_runs(&mut c, "1 0 ENTER 2 0 f / 1", 1);
    assert!(runs <= 150, "{runs} runs of the function");
    assert_ne!(c.display().text, "Error 8");
    assert_eq!(c.z().to_f64(), 0.0);
    assert!(c.x().to_f64() > 1e40, "X = {}", c.x());
}

/// Page 224: round-off makes [(|x| + 1) + 1E15]² − 1E30 exactly zero at 1.
#[test]
fn round_off_makes_a_root_p224() {
    let routine: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("g CHS", "43 16"),
        ("1", "1"),
        ("+", "40"),
        ("EEX", "26"),
        ("1", "1"),
        ("5", "5"),
        ("+", "40"),
        ("g sqrt", "43 11"),
        ("EEX", "26"),
        ("3", "3"),
        ("0", "0"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[routine]);
    assert_eq!(run(&mut c, "1 ENTER 2 f / 1"), "1.0000");
    assert_eq!(c.z().to_f64(), 0.0);
}

/// Pages 231-233: f(x) = 3 + e^(−|x|/10) − 2e^(x²e^(−|x|)) has a horizontal asymptote, a
/// minimum of |f| and a flat start, and SOLVE stops with Error 8 at each.
#[test]
fn error_8_cases_pp231_233() {
    let g: Lines = &[
        ("f SST . 0", "42,21,.0"),
        ("g CHS", "43 16"),
        ("CHS", "16"),
        ("ex", "12"),
        ("x<>y", "34"),
        ("g sqrt", "43 11"),
        ("*", "20"),
        ("ex", "12"),
        ("2", "2"),
        ("*", "20"),
        ("CHS", "16"),
        ("x<>y", "34"),
        ("g CHS", "43 16"),
        ("CHS", "16"),
        ("1", "1"),
        ("0", "0"),
        ("/", "10"),
        ("ex", "12"),
        ("+", "40"),
        ("3", "3"),
        ("+", "40"),
        ("g GSB", "43 32"),
    ];
    // The asymptote: f approaches 1 as x grows.
    let mut c = with(&[g]);
    assert_eq!(run(&mut c, "1 0 ENTER ENTER f / . 0"), "Error 8");
    assert_close(c.z().to_f64(), 1.0, 1e-4, "Z at the asymptote");
    assert!(c.x().to_f64() > 100.0, "X = {}", c.x());
    clear_error(&mut c, 8);
    // The minimum of |f|, which is 0.3784 at 2.0915 (the Handbook's search stops earlier,
    // at 2.1213 where f is 0.3788).
    assert_eq!(run(&mut c, "1 ENTER ENTER f / . 0"), "Error 8");
    assert_close(c.x().to_f64(), 2.0915, 0.04, "X at the minimum");
    assert_close(c.z().to_f64(), 0.3784, 5e-4, "Z at the minimum");
    clear_error(&mut c, 8);
    // A flat start: f is 2.0000 for every x near 1E-20.
    assert_eq!(run(&mut c, "1 EEX CHS 2 0 ENTER ENTER f / . 0"), "Error 8");
    assert_close(c.z().to_f64(), 2.0, 1e-9, "Z in the flat region");
}

/// The polynomial routine of pp. 234-235 at label 2.
const POLYNOMIAL: Lines = &[
    ("f SST 2", "42,21, 2"),
    ("6", "6"),
    ("0", "0"),
    ("*", "20"),
    ("9", "9"),
    ("4", "4"),
    ("4", "4"),
    ("-", "30"),
    ("*", "20"),
    ("3", "3"),
    ("0", "0"),
    ("0", "0"),
    ("3", "3"),
    ("+", "40"),
    ("*", "20"),
    ("6", "6"),
    ("1", "1"),
    ("7", "7"),
    ("1", "1"),
    ("+", "40"),
    ("*", "20"),
    ("2", "2"),
    ("8", "8"),
    ("9", "9"),
    ("0", "0"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// Adds the four deflation lines `x⇄y RCL r - ÷` after `line`, in P/R mode, and returns to
/// Run mode.
#[track_caller]
fn deflate(c: &mut Calculator, line: usize, register: u8) {
    assert_display(c, "g R/S", "000-");
    assert_display(
        c,
        &format!("GTO CHS 0 {} {}", line / 10, line % 10),
        &format!("{line:03}-{:>8}", if line == 26 { "30" } else { "10" }),
    );
    let lines = [
        ("x<>y", format!("{:03}-{:>8}", line + 1, "34")),
        (
            &*format!("RCL {register}"),
            format!("{:03}-{:>8}", line + 2, format!("45  {register}")),
        ),
        ("-", format!("{:03}-{:>8}", line + 3, "30")),
        ("/", format!("{:03}-{:>8}", line + 4, "10")),
    ];
    for (keys, shown) in lines {
        assert_display(c, keys, &shown);
    }
    c.press_keys("g R/S").unwrap();
}

/// Pages 233-238: deflation finds the roots one after the other. The last two are one
/// double root, which the Handbook finds near 8.4999 and 8.5001.
#[test]
fn deflation_pp234_238() {
    let mut c = with(&[POLYNOMIAL]);
    let estimates = "1 0 CHS ENTER 2 0 CHS f / 2";
    assert_eq!(run(&mut c, estimates), "-1.6667");
    c.press_keys("STO 0").unwrap();
    assert_close(c.z().to_f64(), 0.0, 1e-4, "Z");
    deflate(&mut c, 26, 0);
    assert_eq!(run(&mut c, estimates), "0.4000");
    c.press_keys("STO 1").unwrap();
    deflate(&mut c, 30, 1);
    let shown = run(&mut c, estimates);
    assert_ne!(shown, "Error 8", "third root");
    assert_close(c.x().to_f64(), 8.5, 2e-4, "third root");
    c.press_keys("STO 2").unwrap();
    deflate(&mut c, 34, 2);
    let shown = run(&mut c, estimates);
    assert_ne!(shown, "Error 8", "fourth root");
    assert_close(c.x().to_f64(), 8.5, 2e-4, "fourth root");
}

/// A program that SOLVEs label 0 from 0 and 8 and then stores X in R1: R1 changes only
/// if the line after SOLVE ran.
const SOLVE_IN_A_PROGRAM: Lines = &[
    ("f SST sqrt", "42,21,11"),
    ("0", "0"),
    ("ENTER", "36"),
    ("8", "8"),
    ("f / 0", "42,10, 0"),
    ("STO 1", "44  1"),
    ("g GSB", "43 32"),
];

/// Page 192: a root continues at the next line; no root skips it. Both leave the stack
/// the same way and give no Error 8.
#[test]
fn solve_in_a_program_skips_without_a_root_p192() {
    let mut c = with(&[SOLVE_IN_A_PROGRAM, QUADRATIC]);
    c.press_keys("9 9 STO 1").unwrap();
    assert_eq!(run(&mut c, "f sqrt"), "5.0000");
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 5.0);
    assert_eq!(c.run_state(), RunState::Stopped);

    // With |x| + 1 at label 0 there is no root: the STO 1 is skipped and there is no
    // Error 8.
    let no_root: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("g CHS", "43 16"),
        ("1", "1"),
        ("+", "40"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[SOLVE_IN_A_PROGRAM, no_root]);
    c.press_keys("9 9 STO 1").unwrap();
    let shown = run(&mut c, "f sqrt");
    assert_ne!(shown, "Error 8");
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 99.0);
    assert_close(c.x().to_f64(), 0.0, 1e-4, "X");
    assert_close(c.z().to_f64(), 1.0, 1e-8, "Z");
}

/// A routine that calls SOLVE inside the function: label 1 is the function and calls
/// `SOLVE 2`.
#[test]
fn solve_inside_the_function_is_error_7_p193() {
    let nested: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("f / 2", "42,10, 2"),
        ("g GSB", "43 32"),
        ("f SST 2", "42,21, 2"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[nested]);
    let free = c.memory_status().uncommitted_registers;
    assert_eq!(run(&mut c, "0 ENTER 1 f / 1"), "Error 7");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The program stops at the SOLVE inside the function, and the SOLVE is abandoned.
    assert_eq!(c.current_line(), 2);
    assert_eq!(c.memory_status().uncommitted_registers, free);
    clear_error(&mut c, 7);
    // A new SOLVE works (and fails the same way) because nothing is left over.
    assert_eq!(run(&mut c, "0 ENTER 1 f / 1"), "Error 7");
}

/// Page 192: a SOLVE in a program uses one pending return and the function another, so
/// five others are left; from the keyboard six.
#[test]
fn pending_returns_p192() {
    // Labels 1 to 5 call the next label; label 6 calls label 7, which SOLVEs label 0.
    let mut parts: Vec<Lines> = Vec::new();
    let chain: [Lines; 6] = [
        &[
            ("f SST 1", "42,21, 1"),
            ("GSB 2", "32  2"),
            ("g GSB", "43 32"),
        ],
        &[
            ("f SST 2", "42,21, 2"),
            ("GSB 3", "32  3"),
            ("g GSB", "43 32"),
        ],
        &[
            ("f SST 3", "42,21, 3"),
            ("GSB 4", "32  4"),
            ("g GSB", "43 32"),
        ],
        &[
            ("f SST 4", "42,21, 4"),
            ("GSB 5", "32  5"),
            ("g GSB", "43 32"),
        ],
        &[
            ("f SST 5", "42,21, 5"),
            ("GSB 6", "32  6"),
            ("g GSB", "43 32"),
        ],
        &[
            ("f SST 6", "42,21, 6"),
            ("GSB 7", "32  7"),
            ("g GSB", "43 32"),
        ],
    ];
    for p in &chain {
        parts.push(p);
    }
    let seventh: Lines = &[
        ("f SST 7", "42,21, 7"),
        ("0", "0"),
        ("ENTER", "36"),
        ("1", "1"),
        ("0", "0"),
        ("f / 0", "42,10, 0"),
        ("g GSB", "43 32"),
    ];
    parts.push(seventh);
    parts.push(QUADRATIC);
    let mut c = with(&parts);
    // GSB 2 reaches label 7 with 5 returns pending: with the SOLVE's own and the
    // function's that is all seven.
    assert_eq!(run(&mut c, "GSB 2"), "5.0000");
    // GSB 1 leaves 6 pending: the SOLVE has no room.
    assert_eq!(run(&mut c, "GSB 1"), "Error 5");
    assert_eq!(c.current_line(), 24);
    clear_error(&mut c, 5);

    // From the keyboard SOLVE uses none itself: the function can have six levels of its
    // own, and the marker for the call is the seventh.
    let deep: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("GSB 1", "32  1"),
        ("g GSB", "43 32"),
        ("f SST 1", "42,21, 1"),
        ("GSB 2", "32  2"),
        ("g GSB", "43 32"),
        ("f SST 2", "42,21, 2"),
        ("GSB 3", "32  3"),
        ("g GSB", "43 32"),
        ("f SST 3", "42,21, 3"),
        ("GSB 4", "32  4"),
        ("g GSB", "43 32"),
        ("f SST 4", "42,21, 4"),
        ("GSB 5", "32  5"),
        ("g GSB", "43 32"),
        ("f SST 5", "42,21, 5"),
        ("GSB 6", "32  6"),
        ("g GSB", "43 32"),
        ("f SST 6", "42,21, 6"),
        ("3", "3"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[deep]);
    assert_eq!(run(&mut c, "0 ENTER 1 0 f / 0"), "3.0000");
    // As a program line the same function has one level less: the GSB at line 17 meets
    // the full stack, the program stops there with Error 5, and the SOLVE is dropped.
    let main: Lines = &[
        ("f SST sqrt", "42,21,11"),
        ("0", "0"),
        ("ENTER", "36"),
        ("1", "1"),
        ("0", "0"),
        ("f / 0", "42,10, 0"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[deep, main]);
    let free = c.memory_status().uncommitted_registers;
    assert_eq!(run(&mut c, "f sqrt"), "Error 5");
    assert_eq!(c.current_line(), 17);
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// A search whose f is the same at two neighbouring estimates near the root: x² + x −
/// 14.84674236 has its root at 3.385452658 (f = 0 there), and f falls steadily toward it
/// from the right. The search must go on to the root and not stop with Error 8 at the
/// first estimate that rounds to the same f.
#[test]
fn a_root_approached_from_one_side_is_found() {
    let routine: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("g sqrt", "43 11"),
        ("+", "40"),
        ("RCL 1", "45  1"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[routine]);
    c.press_keys("1 4 . 8 4 6 7 4 2 3 6 STO 1").unwrap();
    let shown = run(
        &mut c,
        "6 . 4 0 7 2 1 4 0 3 6 ENTER 1 1 . 4 0 8 9 6 8 0 7 f / 0",
    );
    assert_ne!(shown, "Error 8");
    assert_close(c.x().to_f64(), 3.385_452_658, 2e-9, "X");
}

/// Recording a line while a SOLVE is halted does not count the SOLVE's registers: the
/// edit drops the SOLVE anyway.
#[test]
fn recording_a_line_while_halted_ignores_the_solve_registers() {
    let mut parts: Vec<Lines> = vec![QUADRATIC];
    let padding: Lines = &[
        ("1", "1"),
        ("1", "1"),
        ("1", "1"),
        ("1", "1"),
        ("1", "1"),
        ("1", "1"),
    ];
    parts.push(padding);
    let mut c = with(&parts);
    // 14 bytes fill 2 registers. Start the SOLVE, halt it, then take all but 5 of the
    // free registers: R2 to R57 (56) and 2 for the program leave 6, 5 of them the SOLVE's.
    c.press_keys("0 ENTER 1 0 f / 0").unwrap();
    c.step(3);
    c.press_keys("ON").unwrap();
    assert_eq!(c.run_state(), RunState::Stopped);
    c.press_keys(&dim_keys(58)).unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, 0);
    // A 15th byte needs a third program register, which the SOLVE's five would block.
    assert_display(&mut c, "g R/S GTO CHS 0 1 4 1", "015-       1");
    assert_eq!(c.memory_status().uncommitted_registers, 4);
}

/// Page 193: SOLVE needs five free registers, or it is Error 10. The five are counted
/// as used while the search is in progress.
#[test]
fn solve_needs_five_registers_p193() {
    let mut c = with(&[QUADRATIC]);
    let program_registers = usize::from(c.memory_status().program_registers);
    // Leave 4 free: R2 to R(dd) take dd - 1 of the 64, program memory the rest.
    let dd = 61 - program_registers;
    assert_display(&mut c, &dim_keys(dd), &format!("{dd}.0000"));
    assert_eq!(c.memory_status().uncommitted_registers, 4);
    assert_eq!(run(&mut c, "0 ENTER 1 0 f / 0"), "Error 10");
    // Nothing changed: the estimates are still there.
    assert_eq!([c.x().to_f64(), c.y().to_f64()], [10.0, 0.0]);
    c.press_keys("ENTER").unwrap();
    // One more register and it runs.
    c.press_keys(&dim_keys(dd - 1)).unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, 5);
    assert_eq!(run(&mut c, "0 ENTER 1 0 f / 0"), "5.0000");
    // It holds no registers once it has finished.
    assert_eq!(c.memory_status().uncommitted_registers, 5);
}

/// The keys of `dd DIM (i)`.
fn dim_keys(dd: usize) -> String {
    let digits: Vec<String> = dd.to_string().chars().map(String::from).collect();
    format!("{} f SIN COS", digits.join(" "))
}

/// Appendix C and p. 193: the five registers are held while the SOLVE is halted inside
/// the function, and released when it is dropped.
#[test]
fn halted_solve_holds_its_registers() {
    let mut c = with(&[QUADRATIC]);
    let free = c.memory_status().uncommitted_registers;
    c.press_keys("0 ENTER 1 0 f / 0").unwrap();
    assert_eq!(c.run_state(), RunState::Running);
    assert_eq!(c.display().text, "running");
    // Any key halts the function at the current line.
    c.step(3);
    c.press_keys("ON").unwrap();
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.memory_status().uncommitted_registers, free - 5);
    // RTN from the keyboard drops the SOLVE and frees its registers.
    c.press_keys("g GSB").unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, free);
    assert_eq!(c.current_line(), 0);
    // R/S now does not resume a search.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// Every place that clears the return stack also drops a SOLVE in progress.
#[test]
fn clearing_the_return_stack_drops_the_solve() {
    let halted = || {
        let mut c = with(&[QUADRATIC]);
        c.press_keys("0 ENTER 1 0 f / 0").unwrap();
        c.step(3);
        c.press_keys("ON").unwrap();
        assert_eq!(c.run_state(), RunState::Stopped);
        c
    };
    let free = with(&[QUADRATIC]).memory_status().uncommitted_registers;
    for keys in [
        "GSB 0",
        "f RDN",
        "GTO CHS 0 0 1",
        "g R/S GTO CHS 0 0 1 g R/S",
    ] {
        let mut c = halted();
        assert_eq!(c.memory_status().uncommitted_registers, free - 5, "{keys}");
        c.press_keys(keys).unwrap();
        run_to_stop(&mut c);
        assert_eq!(c.memory_status().uncommitted_registers, free, "{keys}");
    }
    // An edit in P/R mode.
    let mut c = halted();
    c.press_keys("g R/S 1").unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, free);
    // A program load.
    let mut c = halted();
    let text = c.save_program();
    c.load_program(&text).unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// Halting with R/S inside the function and resuming reaches the same root (p. 183 and
/// the rules of R/S).
#[test]
fn run_stop_halts_and_resumes_the_solve() {
    let plain = {
        let mut c = with(&[QUADRATIC]);
        run(&mut c, "0 ENTER 1 0 f / 0")
    };
    // The same function with an R/S at its start halts at every evaluation.
    let halting: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("R/S", "31"),
        ("3", "3"),
        ("-", "30"),
        ("*", "20"),
        ("1", "1"),
        ("0", "0"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[halting]);
    c.press_keys("0 ENTER 1 0 f / 0").unwrap();
    let mut halts = 0;
    loop {
        run_to_stop(&mut c);
        if c.current_line() == 0 || halts > 600 {
            break;
        }
        // Halted inside the function with x in X (and in Y, Z and T).
        let x = c.x().to_f64();
        assert_eq!(stack(&c), [x, x, x, x]);
        halts += 1;
        c.press_keys("R/S").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
    }
    assert!(halts >= 5, "{halts} halts");
    assert_eq!(c.display().text, plain);
    assert_eq!(c.x().to_f64(), 5.0);
}

/// (x − 3)x − 4 at label 0, keyed with one-digit numbers: SST ends the entry of a number
/// after each key, so a two-digit constant would be two numbers when single-stepped.
const SINGLE_DIGIT_QUADRATIC: Lines = &[
    ("f SST 0", "42,21, 0"),
    ("3", "3"),
    ("-", "30"),
    ("*", "20"),
    ("4", "4"),
    ("-", "30"),
    ("g GSB", "43 32"),
];

/// SST on a SOLVE line starts the search and stops at the function's first line; SST
/// through the function's RTN lets the solver run, and the last SST ends as SOLVE does.
#[test]
fn single_step_through_a_solve() {
    let mut c = with(&[SOLVE_IN_A_PROGRAM, SINGLE_DIGIT_QUADRATIC]);
    c.press_keys("GTO sqrt").unwrap();
    assert_eq!(c.current_line(), 1);
    // LBL A, 0, ENTER and 8 run first.
    for _ in 0..4 {
        c.press_keys("SST").unwrap();
        assert_eq!(c.run_state(), RunState::Stopped);
    }
    assert_eq!(c.current_line(), 5);
    c.press_keys("SST").unwrap();
    // The function starts at line 8 (LBL 0); the stack holds the first estimate.
    assert_eq!(c.current_line(), 8);
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(stack(&c), [0.0, 0.0, 0.0, 0.0]);
    let mut evaluations = 1;
    let mut steps = 0;
    while c.current_line() != 6 {
        let was_rtn = c.current_line() == 14;
        c.press_keys("SST").unwrap();
        steps += 1;
        assert!(steps < 3000, "the search does not end");
        if was_rtn {
            // The RTN gave f to the solver: either another run starts at the label or
            // the SOLVE is over and the program goes on at the line after it.
            assert!([8, 6].contains(&c.current_line()), "{}", c.current_line());
            if c.current_line() == 8 {
                evaluations += 1;
            }
        }
    }
    assert!(evaluations > 3);
    assert_eq!(c.x().to_f64(), 4.0);
    assert_eq!(c.z().to_f64(), 0.0);
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 0.0);
    c.press_keys("SST").unwrap();
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 4.0);
}

/// Error 4 for a missing label, from the keyboard and from a program, and Error 1 for a
/// descriptor given as an estimate.
#[test]
fn missing_label_and_descriptor_estimates() {
    let mut c = with(&[QUADRATIC]);
    assert_display(&mut c, "0 ENTER 1 0 f / 9", "Error 4");
    clear_error(&mut c, 4);
    assert_eq!(c.run_state(), RunState::Stopped);
    // The same SOLVE as a program line: the program stops at it.
    let mut c = with(&[
        &[
            ("f SST sqrt", "42,21,11"),
            ("f / 9", "42,10, 9"),
            ("g GSB", "43 32"),
        ],
        QUADRATIC,
    ]);
    assert_eq!(run(&mut c, "f sqrt"), "Error 4");
    assert_eq!(c.current_line(), 2);
    clear_error(&mut c, 4);
    // A descriptor in X: DIM A, then RCL MATRIX A.
    let mut c = with(&[QUADRATIC]);
    assert_display(&mut c, "2 ENTER 2 f SIN sqrt RCL CHS sqrt", "A     2   2");
    assert_display(&mut c, "f / 0", "Error 1");
}

/// The imaginary stack is not touched by SOLVE, and the real part of X is f(x) (p. 181 and
/// the Advanced Functions Handbook p. 63). The function adds a register to X, which
/// leaves the imaginary stack alone.
#[test]
fn complex_mode_uses_the_real_stack() {
    let add_r5: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("RCL + 5", "45,40, 5"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[add_r5]);
    c.press_keys("3 CHS STO 5").unwrap();
    // f I with 4 in Y and 5 in X leaves 4 + 5i in X, 0 in Y.
    c.press_keys("4 ENTER 5 f TAN").unwrap();
    assert!(c.is_complex_mode());
    let before = {
        let i = c.imaginary_stack().unwrap();
        [i.x(), i.y(), i.z(), i.t()].map(|r| r.to_f64())
    };
    assert_eq!(before[0], 5.0);
    assert_eq!(run(&mut c, "f / 0"), "3.0000");
    assert_eq!(c.x().to_f64(), 3.0);
    let after = {
        let i = c.imaginary_stack().unwrap();
        [i.x(), i.y(), i.z(), i.t()].map(|r| r.to_f64())
    };
    assert_eq!(before, after);
    assert!(c.is_complex_mode());
}

/// The listing of SOLVE and its keycodes, in USER mode too, and a program with SOLVE saved
/// as text and loaded back.
#[test]
fn listing_and_program_text() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f / 0", "42,10, 0"),
            ("f / . 2", "42,10,.2"),
            ("f / sqrt", "42,10,11"),
            ("f / f 1/x", "42,10,15"),
            ("f RCL f / sqrt f RCL", "42,10,11"),
        ],
    );
    assert_eq!(c.program_lines().len(), 5);
    assert!(
        c.program_lines()
            .iter()
            .all(|op| matches!(op, Op::Solve(_)))
    );
    // Two bytes each: 10 bytes in 2 registers.
    assert_eq!(c.memory_status().program_registers, 2);
    let text = c.save_program();
    assert!(text.contains("001-42,10, 0  # SOLVE 0"), "{text}");
    assert!(text.contains("002-42,10,.2  # SOLVE .2"), "{text}");
    assert!(text.contains("003-42,10,11  # SOLVE A"), "{text}");
    assert!(text.contains("004-42,10,15  # SOLVE E"), "{text}");
    let mut other = Calculator::new();
    other.load_program(&text).unwrap();
    assert_eq!(other.program_lines(), c.program_lines());
    assert_eq!(other.save_program(), text);
    // A line with a keycode that is not a label is rejected, and so is SOLVE I.
    for bad in ["001-42,10,25", "001-42,10", "001-42,10,16"] {
        assert!(Calculator::new().load_program(bad).is_err(), "{bad}");
    }
}
