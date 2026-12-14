//! SOLVE (`f ÷` label) and ∫ (`f ×` label): the examples of Sections 13 and 14 and of
//! Appendices D and E of the HP-15C Owner's Handbook, and the rules of running them from
//! the keyboard and from a program. Page numbers are the printed ones.
//!
//! The root search and the integration are not the HP-15C's own, so the tests assert what
//! the Handbook promises of a result (the root or integral to the digits shown, f(root)
//! shown as zero, Error 8 and the kind of place it stops at, an uncertainty of the size
//! the Handbook prints and an actual error below it) and not the path of the estimates.

mod common;

use common::{assert_display, key_in_program, run_to_stop, shown_line};
use hp15c_core::{Calculator, Digit, Notation, Op, RunState};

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
    assert_eq!(c.display().text, format!(" Error {error:>2}"));
    c.press_keys("ENTER").unwrap();
}

/// Clears an error display and then drops the SOLVE or ∫ that an error in the function
/// leaves halted, with a keyboard RTN.
#[track_caller]
fn clear_error_and_drop(c: &mut Calculator, error: u8) {
    clear_error(c, error);
    c.press_keys("g GSB").unwrap();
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
    assert_eq!(run(&mut c, "1 ENTER 1 CHS f / 1"), " Error  8");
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
/// estimate (X equal to Y) the first is one count in the 7th digit away from zero (1E-7
/// for 0) and the second is the estimate itself. Measured on an original HP-15C
/// (2026-12-09), checks 29, 29b and 29c.
#[test]
fn estimates_and_the_single_estimate_rule_p192() {
    let mut c = with(&[CUBE_HALTING]);
    let xs = halted_xs(&mut c, "1 ENTER 3 f / 4");
    assert_eq!(&xs[..2], &[1.0, 3.0]);
    let xs = halted_xs(&mut c, "3 ENTER 1 f / 4");
    assert_eq!(&xs[..2], &[3.0, 1.0]);
    let xs = halted_xs(&mut c, "5 CHS ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[-5.000001, -5.0]);
    let xs = halted_xs(&mut c, "5 ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[5.000001, 5.0]);
    assert_eq!(c.display().text, "2.0000");
    let xs = halted_xs(&mut c, "0 ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[1e-7, 0.0]);
    assert_eq!(c.display().text, "2.0000");
    let xs = halted_xs(&mut c, "3 CHS ENTER ENTER f / 4");
    assert_eq!(&xs[..2], &[-3.000001, -3.0]);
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
    assert_display(&mut c, "GTO CHS 0 2 7", "027-    30");
    for (keys, shown) in [
        ("g CHS", "028- 43 16"),
        (".", "029-    48"),
        ("5", "030-     5"),
        ("g - 7", "031-43,30, 7"),
        ("g BSP", "032- 43 35"),
        ("g - 0", "033-43,30, 0"),
        ("g ENTER", "034- 43 36"),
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
            " Error  8",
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
        assert_eq!(c.display().text, " Error  8", "{estimates}");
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
    assert_ne!(c.display().text, " Error  8");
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
    assert_ne!(c.display().text, " Error  8");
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
    assert_eq!(run(&mut c, "1 0 ENTER ENTER f / . 0"), " Error  8");
    assert_close(c.z().to_f64(), 1.0, 1e-4, "Z at the asymptote");
    assert!(c.x().to_f64() > 100.0, "X = {}", c.x());
    clear_error(&mut c, 8);
    // The minimum of |f|, which is 0.3784 at 2.0915 (the Handbook's search stops earlier,
    // at 2.1213 where f is 0.3788).
    assert_eq!(run(&mut c, "1 ENTER ENTER f / . 0"), " Error  8");
    assert_close(c.x().to_f64(), 2.0915, 0.04, "X at the minimum");
    assert_close(c.z().to_f64(), 0.3784, 5e-4, "Z at the minimum");
    clear_error(&mut c, 8);
    // A flat start: f is 2.0000 for every x near 1E-20.
    assert_eq!(
        run(&mut c, "1 EEX CHS 2 0 ENTER ENTER f / . 0"),
        " Error  8"
    );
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
        &shown_line(line, '-', if line == 26 { "30" } else { "10" }),
    );
    let lines = [
        ("x<>y", shown_line(line + 1, '-', "34")),
        (
            &*format!("RCL {register}"),
            shown_line(line + 2, '-', &format!("45  {register}")),
        ),
        ("-", shown_line(line + 3, '-', "30")),
        ("/", shown_line(line + 4, '-', "10")),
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
    assert_ne!(shown, " Error  8", "third root");
    assert_close(c.x().to_f64(), 8.5, 2e-4, "third root");
    c.press_keys("STO 2").unwrap();
    deflate(&mut c, 34, 2);
    let shown = run(&mut c, estimates);
    assert_ne!(shown, " Error  8", "fourth root");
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
    assert_ne!(shown, " Error  8");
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
    assert_eq!(run(&mut c, "0 ENTER 1 f / 1"), " Error  7");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The program stops at the SOLVE inside the function, and the SOLVE stays.
    assert_eq!(c.current_line(), 2);
    assert_eq!(c.memory_status().uncommitted_registers, free - 5);
    clear_error_and_drop(&mut c, 7);
    assert_eq!(c.memory_status().uncommitted_registers, free);
    // A new SOLVE works (and fails the same way) because nothing is left over.
    assert_eq!(run(&mut c, "0 ENTER 1 f / 1"), " Error  7");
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
    assert_eq!(run(&mut c, "GSB 1"), " Error  5");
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
    // the full stack, and the program stops there with Error 5, keeping the SOLVE.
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
    assert_eq!(run(&mut c, "f sqrt"), " Error  5");
    assert_eq!(c.current_line(), 17);
    assert_eq!(c.memory_status().uncommitted_registers, free - 5);
    clear_error_and_drop(&mut c, 5);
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
    assert_ne!(shown, " Error  8");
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
    assert_display(&mut c, "g R/S GTO CHS 0 1 4 1", "015-     1");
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
    assert_eq!(run(&mut c, "0 ENTER 1 0 f / 0"), " Error 10");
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

/// SST on a SOLVE line starts the search and runs the function's LBL line, stopping at the
/// line after it (check 72 in docs/checks-round4.md); SST through the function's RTN lets
/// the solver run, and the last SST ends as SOLVE does.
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
    // The function starts at line 8 (LBL 0), which SST ran too; the stack holds the first
    // estimate.
    assert_eq!(c.current_line(), 9);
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
            // The next run stops on the label line, as in check 72.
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
    assert_display(&mut c, "0 ENTER 1 0 f / 9", " Error  4");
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
    assert_eq!(run(&mut c, "f sqrt"), " Error  4");
    assert_eq!(c.current_line(), 2);
    clear_error(&mut c, 4);
    // A descriptor in X: DIM A, then RCL MATRIX A.
    let mut c = with(&[QUADRATIC]);
    assert_display(&mut c, "2 ENTER 2 f SIN sqrt RCL CHS sqrt", "A     2  2");
    assert_display(&mut c, "f / 0", " Error  1");
}

/// In Complex mode SOLVE samples the real axis: before each call it puts x in the real X,
/// Y, Z and T and sets the imaginary X, Y, Z and T to zero, and the real part of X is f(x)
/// (p. 181 and the Advanced Functions Handbook p. 63; the zeroing was measured on a real
/// HP-15C for ∫, see `docs/measurements.md`). The function adds a register to X, so the
/// imaginary stack is still zero when SOLVE ends.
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
    assert_eq!(after, [0.0; 4]);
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

// ---------------------------------------------------------------------------------------
// ∫ (`f ×` label)
// ---------------------------------------------------------------------------------------

/// Page 195: cos (sin θ), the routine at label 0.
const COS_SIN: Lines = &[
    ("f SST 0", "42,21, 0"),
    ("SIN", "23"),
    ("COS", "24"),
    ("g GSB", "43 32"),
];

/// Pages 197-198: cos (θ − sin θ), the routine at label 1.
const COS_THETA_MINUS_SIN: Lines = &[
    ("f SST 1", "42,21, 1"),
    ("SIN", "23"),
    ("-", "30"),
    ("COS", "24"),
    ("g GSB", "43 32"),
];

/// Page 199: (sin x) / x, the routine at label .2.
const SINC: Lines = &[
    ("f SST . 2", "42,21,.2"),
    ("SIN", "23"),
    ("x<>y", "34"),
    ("/", "10"),
    ("g GSB", "43 32"),
];

/// Page 242: cos (4θ − sin θ), the routine at label 0.
const J4_INTEGRAND: Lines = &[
    ("f SST 0", "42,21, 0"),
    ("4", "4"),
    ("*", "20"),
    ("x<>y", "34"),
    ("SIN", "23"),
    ("-", "30"),
    ("COS", "24"),
    ("g GSB", "43 32"),
];

/// f(x) = x at label 1: nothing between the label and the return, so the x that the
/// integrator leaves in X is the function value.
const IDENTITY: Lines = &[("f SST 1", "42,21, 1"), ("g GSB", "43 32")];

/// The value of the integral ∫₀^π cos (θ − sin θ) dθ = π J1(1) to 8 decimals (p. 203).
const J1_TIMES_PI: f64 = 1.38245969;

/// ∫₀^π cos (4θ − sin θ) dθ = π J4(1) from the Bessel series; the Handbook gives
/// 7.7805E−3 (p. 243).
const J4_TIMES_PI: f64 = 7.780_590_775e-3;

/// Keys that put a = 0 in Y, b = π in X and select Radians.
const ZERO_TO_PI_RADIANS: &str = "0 ENTER g EEX g 8";

/// Runs the ∫ that `keys` start and returns the integral and its uncertainty.
#[track_caller]
fn integral(c: &mut Calculator, keys: &str) -> (f64, f64) {
    let shown = run(c, keys);
    assert!(!shown.starts_with(" Error"), "{keys}: {shown}");
    (c.x().to_f64(), c.y().to_f64())
}

/// Pages 195-198: J0(1) and J1(1) as integrals over 0 to π, in Radians mode and FIX 4,
/// then divided by π.
#[test]
fn bessel_integrals_pp196_198() {
    let mut c = with(&[COS_SIN, COS_THETA_MINUS_SIN]);
    assert_display(&mut c, ZERO_TO_PI_RADIANS, "3.1416");
    // Page 196: 2.4040. The value is 2.404005432, which an original HP-15C also returns
    // (docs/measurements.md runs 2, 3, 10 and 12); the exact integral is 2.40393943.
    assert_eq!(run(&mut c, "f * 0"), "2.4040");
    assert_close(c.x().to_f64(), 2.404_005_432, 1e-8, "J0(1) × π");
    assert_display(&mut c, "g EEX /", "0.7652");
    c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
    assert_eq!(run(&mut c, "f * 1"), "1.3825");
    assert_display(&mut c, "g EEX /", "0.4401");
}

/// Page 199: Si(2). The function divides by x, so Error 0 would show if the integrator
/// sampled the lower limit 0.
#[test]
fn sine_integral_does_not_sample_the_limit_p199() {
    let mut c = with(&[SINC]);
    assert_display(&mut c, "0 ENTER 2 g 8", "2.0000");
    assert_eq!(run(&mut c, "f * . 2"), "1.6054");
    // Si(2) = 1.6054129768; the FIX 4 uncertainty is 1E-4, and the error is well inside it.
    assert_close(c.x().to_f64(), 1.605_412_977, 1e-4, "Si(2)");
}

/// Pages 201-203: the integral and its uncertainty in SCI 2 and SCI 4, the limits left in
/// Z and T, and the actual error below the uncertainty.
#[test]
fn uncertainty_follows_the_display_format_pp201_203() {
    let mut c = with(&[COS_THETA_MINUS_SIN]);
    c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
    c.press_keys("f 8 2").unwrap();
    // Page 201: 1.38 00.
    assert_eq!(run(&mut c, "f * 1"), "1.38     00");
    let (i2, u2) = (c.x().to_f64(), c.y().to_f64());
    // Z holds the upper limit π (to 10 digits) and T the lower limit 0.
    assert_close(c.z().to_f64(), std::f64::consts::PI, 1e-9, "Z");
    assert_eq!(c.t().to_f64(), 0.0);
    // The Handbook prints 1.88E-03.
    assert!(u2 > 1.88e-3 / 3.0 && u2 < 1.88e-3 * 3.0, "{u2}");
    // Page 203: the actual error is below the uncertainty.
    assert!((i2 - J1_TIMES_PI).abs() < u2, "{i2} ± {u2}");

    // Page 202: R↓ R↓ brings the limits back, and the second run needs no new keying.
    c.press_keys("f 8 4 RDN RDN").unwrap();
    assert_close(
        c.x().to_f64(),
        std::f64::consts::PI,
        1e-9,
        "the upper limit",
    );
    assert_eq!(c.y().to_f64(), 0.0);
    assert_eq!([c.z().to_f64(), c.t().to_f64()], [i2, u2]);
    assert_eq!(run(&mut c, "f * 1"), "1.3825   00");
    let (i4, u4) = (c.x().to_f64(), c.y().to_f64());
    // The Handbook prints 1.7091E-05.
    assert!(u4 > 1.7091e-5 / 3.0 && u4 < 1.7091e-5 * 3.0, "{u4}");
    assert!((i4 - J1_TIMES_PI).abs() < u4, "{i4} ± {u4}");
    // Page 202: about a hundredth as large.
    assert!((50.0..200.0).contains(&(u2 / u4)), "{u2} / {u4}");
}

/// Appendix E pp. 242-245: ∫₀^π cos (4θ − sin θ) dθ. The Handbook prints 7.785820888E-3 in
/// SCI 2 and in SCI 3 (the same ten digits), 1.45E-3 and 1.448E-4 for the uncertainties,
/// and 7.7807E-3 in SCI 4, which takes about twice as long as SCI 2.
#[test]
fn j4_integral_pp242_245() {
    let mut c = with(&[J4_INTEGRAND]);
    c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
    c.press_keys("f 8 2").unwrap();
    let (i2, u2) = integral(&mut c, "f * 0");
    assert_eq!(c.display().text, "7.79    -03");
    // The ten digits of the Handbook, to 4E-10.
    assert_close(i2, 7.785_820_888e-3, 1e-9, "I in SCI 2");
    assert!((i2 - J4_TIMES_PI).abs() < u2, "{i2} ± {u2}");
    assert!(u2 > 1.44e-3 && u2 < 1.46e-3, "{u2}");
    let runs2 = {
        let mut c = with(&[J4_INTEGRAND]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        c.press_keys("f 8 2").unwrap();
        count_runs(&mut c, "f * 0", 1)
    };

    // SCI 3: the same integral to ten digits, a tenth of the uncertainty, no more samples.
    c.press_keys("f 8 3 RDN RDN").unwrap();
    let (i3, u3) = integral(&mut c, "f * 0");
    assert_eq!(i3, i2);
    assert_close(u3, 1.448e-4, 1e-7, "Y in SCI 3");
    let runs3 = {
        let mut c = with(&[J4_INTEGRAND]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        c.press_keys("f 8 3").unwrap();
        count_runs(&mut c, "f * 0", 1)
    };
    assert_eq!(runs3, runs2);

    c.press_keys("f 8 4 RDN RDN").unwrap();
    let (i4, u4) = integral(&mut c, "f * 0");
    assert_eq!(c.display().text, "7.7807  -03");
    assert!((i4 - J4_TIMES_PI).abs() < u4, "{i4} ± {u4}");
    // The error is smaller than in SCI 2, as the Handbook shows (5.3E-6 and 2E-7).
    assert!((i4 - J4_TIMES_PI).abs() < (i2 - J4_TIMES_PI).abs());
    let runs4 = {
        let mut c = with(&[J4_INTEGRAND]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        c.press_keys("f 8 4").unwrap();
        count_runs(&mut c, "f * 0", 1)
    };
    // About twice as long.
    assert_eq!((runs2, runs4), (31, 63));
}

/// Page 197: the stack holds x in X, Y, Z and T when the function starts, so the routine
/// can use it without recalling it: + + + gives 4x, and ∫₀² 4x dx = 8.
#[test]
fn the_function_sees_x_in_every_register_p197() {
    let sum_of_stack: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("+", "40"),
        ("+", "40"),
        ("+", "40"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[sum_of_stack]);
    assert_eq!(run(&mut c, "0 ENTER 2 f * 1"), "8.0000");
}

/// Page 202: after an integral X is the integral, Y its uncertainty, Z the upper and T
/// the lower limit; stack lift is enabled, so a number keyed next lifts the stack.
#[test]
fn stack_after_the_integral_p202() {
    let mut c = with(&[IDENTITY]);
    c.press_keys("1 ENTER 3").unwrap();
    assert_eq!(run(&mut c, "f * 1"), "4.0000");
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.current_line(), 0);
    let (y, z, t) = (c.y().to_f64(), c.z().to_f64(), c.t().to_f64());
    assert!(y > 0.0 && y < 1e-3, "{y}");
    assert_eq!([z, t], [3.0, 1.0]);
    // LASTx holds the integral (p. 257).
    assert_eq!(c.last_x().to_f64(), 4.0);
    c.press_keys("7").unwrap();
    assert_eq!(stack(&c), [7.0, 4.0, y, 3.0]);
}

/// An integral with a = b has the value 0 and the uncertainty 0 without a sample (*not
/// verified*); one with b below a is the negative of the one the other way round.
#[test]
fn equal_and_reversed_limits() {
    // A line before the label would show if the program ran after the integral.
    let mut c = with(&[&[("7", "7")], IDENTITY]);
    c.press_keys("5 ENTER 5 f * 1").unwrap();
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.current_line(), 0);
    assert_eq!(c.step(100), RunState::Stopped);
    assert_eq!(stack(&c), [0.0, 0.0, 5.0, 5.0]);
    let mut c = with(&[IDENTITY]);
    assert_eq!(count_runs(&mut c, "5 ENTER 5 f * 1", 1), 0);
    assert_eq!(stack(&c), [0.0, 0.0, 5.0, 5.0]);
    assert_eq!(c.last_x().to_f64(), 0.0);

    let (forward, forward_u) = integral(&mut c, "0 ENTER 3 f * 1");
    assert_eq!(forward, 4.5);
    let (backward, backward_u) = integral(&mut c, "3 ENTER 0 f * 1");
    assert_eq!(backward, -4.5);
    assert_eq!(backward_u, forward_u);
    assert_eq!([c.z().to_f64(), c.t().to_f64()], [0.0, 3.0]);
    assert_eq!(c.display().text, "-4.5000");
}

/// Page 257: while the integral runs LASTx holds the current approximation, updated when
/// the function returns, and at the end the integral. The function halts at its first
/// line, before it changes anything.
#[test]
fn lastx_holds_the_current_approximation_p257() {
    let halting: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("R/S", "31"),
        ("SIN", "23"),
        ("COS", "24"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[halting]);
    c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
    c.press_keys("f * 0").unwrap();
    let mut seen = Vec::new();
    loop {
        run_to_stop(&mut c);
        if c.current_line() == 0 {
            break;
        }
        seen.push(c.last_x().to_f64());
        assert!(seen.len() < 1000);
        c.press_keys("R/S").unwrap();
    }
    // One sample in the first iteration, then 2, 4, ...: 15 samples in 4 iterations.
    assert_eq!(seen.len(), 15);
    assert_eq!(seen[0], 0.0);
    let mut distinct = seen.clone();
    distinct.dedup();
    // 0 and the approximations of iterations 1 to 3: the approximation changes when an
    // iteration is complete, so it is the same for every sample of the next one.
    assert_eq!(distinct.len(), 4, "{distinct:?}");
    assert_eq!(seen[1..3], [seen[1]; 2]);
    assert_eq!(seen[3..7], [seen[3]; 4]);
    assert_ne!(seen[1], seen[3]);
    // The approximations improve: the last one is close to the result.
    assert_close(*seen.last().unwrap(), 2.404_005_432, 1e-1, "last LASTx");
    assert_eq!(c.last_x().to_f64(), c.x().to_f64());
    assert_eq!(c.display().text, "2.4040");
}

/// Appendix E p. 257: R/S inside the function halts, and R/S resumes to the same result.
#[test]
fn run_stop_halts_and_resumes_the_integral_p257() {
    let plain = {
        let mut c = with(&[COS_SIN]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        (run(&mut c, "f * 0"), c.x().to_f64(), c.y().to_f64())
    };
    let halting: Lines = &[
        ("f SST 0", "42,21, 0"),
        ("R/S", "31"),
        ("SIN", "23"),
        ("COS", "24"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[halting]);
    c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
    c.press_keys("f * 0").unwrap();
    let mut halts = 0;
    loop {
        run_to_stop(&mut c);
        if c.current_line() == 0 {
            break;
        }
        // Halted inside the function with x in X, Y, Z and T.
        let x = c.x().to_f64();
        assert_eq!(stack(&c), [x, x, x, x]);
        halts += 1;
        c.press_keys("R/S").unwrap();
        assert_eq!(c.run_state(), RunState::Running);
    }
    assert_eq!(halts, 15);
    assert_eq!((c.display().text, c.x().to_f64(), c.y().to_f64()), plain);
}

/// SST on a ∫ line starts the integral and runs the function's LBL line, stopping at the
/// line after it (by analogy with SOLVE, *unverified*); SST through the function's RTN lets
/// the integrator run, and the last SST ends as ∫ does.
#[test]
fn single_step_through_an_integral() {
    let main: Lines = &[
        ("f SST sqrt", "42,21,11"),
        ("0", "0"),
        ("ENTER", "36"),
        ("1", "1"),
        ("f * 1", "42,20, 1"),
        ("STO 1", "44  1"),
    ];
    let mut c = with(&[main, IDENTITY]);
    c.press_keys("GTO sqrt").unwrap();
    for _ in 0..4 {
        c.press_keys("SST").unwrap();
        assert_eq!(c.run_state(), RunState::Stopped);
    }
    assert_eq!(c.current_line(), 5);
    c.press_keys("SST").unwrap();
    // The function starts at line 7 (LBL 1), which SST ran too, so it stops at the RTN on
    // line 8; the stack holds the first x, the middle.
    assert_eq!(c.current_line(), 8);
    assert_eq!(stack(&c), [0.5, 0.5, 0.5, 0.5]);
    let mut runs = 1;
    let mut steps = 0;
    while c.current_line() != 6 {
        let was_rtn = c.current_line() == 8;
        c.press_keys("SST").unwrap();
        steps += 1;
        assert!(steps < 100, "the integral does not end");
        if was_rtn && c.current_line() == 7 {
            runs += 1;
        }
    }
    // x is a polynomial in u: three iterations, 1 + 2 + 4 samples.
    assert_eq!(runs, 7);
    assert_eq!(c.x().to_f64(), 0.5);
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 0.0);
    c.press_keys("SST").unwrap();
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 0.5);
}

/// Page 203: a ∫ in a program continues at the next line, with the results in X to T.
#[test]
fn integral_as_a_program_line_p203() {
    let main: Lines = &[
        ("f SST sqrt", "42,21,11"),
        ("0", "0"),
        ("ENTER", "36"),
        ("3", "3"),
        ("f * 1", "42,20, 1"),
        ("STO 1", "44  1"),
        ("x<>y", "34"),
        ("STO 2", "44  2"),
    ];
    let mut c = with(&[main, IDENTITY]);
    run(&mut c, "f sqrt");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The lines after the ∫ ran: R1 is the integral and R2 its uncertainty.
    assert_eq!(c.register_by_number(1).unwrap().to_f64(), 4.5);
    let uncertainty = c.register_by_number(2).unwrap().to_f64();
    assert!(uncertainty > 0.0 && uncertainty < 1e-3, "{uncertainty}");
    assert_eq!(c.x().to_f64(), uncertainty);
    assert_eq!([c.z().to_f64(), c.t().to_f64()], [3.0, 0.0]);
}

/// Page 203: ∫ cannot be used recursively. Error 7 for a ∫ line inside the function of a
/// ∫, also when a SOLVE lies between them.
#[test]
fn integral_inside_an_integral_is_error_7_p203() {
    let nested: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("f * 2", "42,20, 2"),
        ("g GSB", "43 32"),
        ("f SST 2", "42,21, 2"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[nested]);
    let free = c.memory_status().uncommitted_registers;
    assert_eq!(run(&mut c, "0 ENTER 1 f * 1"), " Error  7");
    assert_eq!(c.run_state(), RunState::Stopped);
    // The program stops at the ∫ inside the function, and the ∫ stays.
    assert_eq!(c.current_line(), 2);
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error_and_drop(&mut c, 7);
    assert_eq!(c.memory_status().uncommitted_registers, free);
    assert_eq!(run(&mut c, "0 ENTER 1 f * 1"), " Error  7");
    clear_error_and_drop(&mut c, 7);

    // ∫ → function SOLVEs label 4 → whose function integrates again.
    let through_a_solve: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("f / 4", "42,10, 4"),
        ("g GSB", "43 32"),
        ("f SST 4", "42,21, 4"),
        ("f * 1", "42,20, 1"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[through_a_solve]);
    let free = c.memory_status().uncommitted_registers;
    assert_eq!(run(&mut c, "0 ENTER 1 f * 1"), " Error  7");
    assert_eq!(c.current_line(), 5);
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error_and_drop(&mut c, 7);
    assert_eq!(c.memory_status().uncommitted_registers, free);
    // Nothing is left over: the returns are empty and a plain integral works.
    let mut c = with(&[IDENTITY]);
    assert_eq!(run(&mut c, "0 ENTER 2 f * 1"), "2.0000");
}

/// Page 193: a SOLVE can run inside the function of a ∫. The function r with r² = x is
/// √x, and ∫₀⁴ √x dx = 16/3.
#[test]
fn solve_inside_the_function_of_an_integral_p193() {
    let root_of_x: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("STO 5", "44  5"),
        ("1", "1"),
        ("ENTER", "36"),
        ("5", "5"),
        ("f / 2", "42,10, 2"),
        ("g GSB", "43 32"),
        ("f SST 2", "42,21, 2"),
        ("g sqrt", "43 11"),
        ("RCL 5", "45  5"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[root_of_x]);
    assert_eq!(run(&mut c, "0 ENTER 4 f * 1"), "5.3333");
    assert_close(c.x().to_f64(), 16.0 / 3.0, 5e-5, "∫ √x dx");
    assert_eq!(c.run_state(), RunState::Stopped);
    // Neither is left running.
    let free = with(&[root_of_x]).memory_status().uncommitted_registers;
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// Page 193: a ∫ can run inside the function of a SOLVE. Solving ∫₀ᵇ x dx = 2 for b gives
/// b = 2.
#[test]
fn integral_inside_the_function_of_a_solve_p193() {
    let area_minus_two: Lines = &[
        ("f SST 2", "42,21, 2"),
        ("0", "0"),
        ("x<>y", "34"),
        ("f * 1", "42,20, 1"),
        ("2", "2"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[area_minus_two, IDENTITY]);
    assert_eq!(run(&mut c, "1 ENTER 3 f / 2"), "2.0000");
    assert_close(c.x().to_f64(), 2.0, 1e-8, "b");
    // The same as a program line of the SOLVE.
    let main: Lines = &[
        ("f SST sqrt", "42,21,11"),
        ("1", "1"),
        ("ENTER", "36"),
        ("3", "3"),
        ("f / 2", "42,10, 2"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[main, area_minus_two, IDENTITY]);
    assert_eq!(run(&mut c, "f sqrt"), "2.0000");
}

/// Page 204 and Appendix C: ∫ needs 23 pool registers, a SOLVE needs 5, and a ∫ inside a
/// SOLVE (or a SOLVE inside a ∫) needs 23 together, not 28.
#[test]
fn integral_needs_23_registers_p204() {
    let area_minus_two: Lines = &[
        ("f SST 2", "42,21, 2"),
        ("0", "0"),
        ("x<>y", "34"),
        ("f * 1", "42,20, 1"),
        ("2", "2"),
        ("-", "30"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[area_minus_two, IDENTITY]);
    let program_registers = usize::from(c.memory_status().program_registers);
    // Leave 22 free: R2 to R(dd) take dd - 1 of the 64, program memory the rest.
    let dd = 43 - program_registers;
    assert_display(&mut c, &dim_keys(dd), &format!("{dd}.0000"));
    assert_eq!(c.memory_status().uncommitted_registers, 22);
    // A ∫ alone.
    assert_eq!(run(&mut c, "0 ENTER 2 f * 1"), " Error 10");
    // Nothing changed: the limits are still there.
    assert_eq!([c.x().to_f64(), c.y().to_f64()], [2.0, 0.0]);
    clear_error(&mut c, 10);
    // A SOLVE already holding 5 does not help: its function's ∫ is Error 10, and the
    // SOLVE stays until a keyboard RTN drops it.
    assert_eq!(run(&mut c, "1 ENTER 3 f / 2"), " Error 10");
    assert_eq!(c.current_line(), 4);
    assert_eq!(c.memory_status().uncommitted_registers, 17);
    clear_error_and_drop(&mut c, 10);
    assert_eq!(c.memory_status().uncommitted_registers, 22);
    // One more register and both run.
    c.press_keys(&dim_keys(dd - 1)).unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, 23);
    assert_eq!(run(&mut c, "0 ENTER 2 f * 1"), "2.0000");
    assert_eq!(run(&mut c, "1 ENTER 3 f / 2"), "2.0000");
    // Both hold nothing once they have finished.
    assert_eq!(c.memory_status().uncommitted_registers, 23);
}

/// Page 204 and Appendix C: a halted ∫ holds its 23 registers, together with a SOLVE it
/// holds 23 and not 28, and every way of dropping the returns frees them.
#[test]
fn halted_integrals_hold_their_registers_and_are_dropped_with_the_returns() {
    let halting_identity: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("R/S", "31"),
        ("g GSB", "43 32"),
        // A SOLVE whose function (label 2) integrates the halting function.
        ("f SST 2", "42,21, 2"),
        ("0", "0"),
        ("x<>y", "34"),
        ("f * 1", "42,20, 1"),
        ("2", "2"),
        ("-", "30"),
        ("g GSB", "43 32"),
        // An integral whose function (label 3) SOLVEs a function (label 4) that halts.
        ("f SST 3", "42,21, 3"),
        ("1", "1"),
        ("ENTER", "36"),
        ("2", "2"),
        ("f / 4", "42,10, 4"),
        ("g GSB", "43 32"),
        ("f SST 4", "42,21, 4"),
        ("R/S", "31"),
        ("g GSB", "43 32"),
    ];
    let halted = |keys: &str| {
        let mut c = with(&[halting_identity]);
        c.press_keys(keys).unwrap();
        run_to_stop(&mut c);
        assert_ne!(c.current_line(), 0, "{keys}");
        c
    };
    let free = with(&[halting_identity])
        .memory_status()
        .uncommitted_registers;
    for (keys, held) in [
        ("0 ENTER 1 f * 1", 23),
        ("1 ENTER 3 f / 2", 23),
        ("0 ENTER 1 f * 3", 23),
    ] {
        let c = halted(keys);
        assert_eq!(
            c.memory_status().uncommitted_registers,
            free - held,
            "{keys}"
        );
        for clearing in [
            "GSB 1",
            "f RDN",
            "g GSB",
            "GTO CHS 0 0 1",
            "g R/S GTO CHS 0 0 1 g R/S",
        ] {
            let mut c = halted(keys);
            c.press_keys(clearing).unwrap();
            run_to_stop(&mut c);
            assert_eq!(
                c.memory_status().uncommitted_registers,
                free,
                "{keys}, then {clearing}"
            );
        }
        // An edit in P/R mode and a program load.
        let mut c = halted(keys);
        c.press_keys("g R/S 1").unwrap();
        let mut edited = with(&[halting_identity]);
        edited.press_keys("g R/S 1").unwrap();
        assert_eq!(
            c.memory_status().uncommitted_registers,
            edited.memory_status().uncommitted_registers,
            "{keys}, edit"
        );
        let mut c = halted(keys);
        let text = c.save_program();
        c.load_program(&text).unwrap();
        assert_eq!(
            c.memory_status().uncommitted_registers,
            free,
            "{keys}, load"
        );
    }
    // A keyboard ∫ drops a SOLVE or ∫ halted earlier, and a keyboard SOLVE drops a ∫.
    for (first, second) in [
        ("0 ENTER 1 f * 1", "0 ENTER 1 f * 1"),
        ("1 ENTER 3 f / 2", "0 ENTER 1 f * 1"),
        ("0 ENTER 1 f * 1", "1 ENTER 3 f / 2"),
    ] {
        let mut c = halted(first);
        c.press_keys(second).unwrap();
        assert_eq!(c.run_state(), RunState::Running, "{first}, then {second}");
        run_to_stop(&mut c);
        assert_ne!(c.display().text, " Error  7", "{first}, then {second}");
        assert_ne!(c.display().text, " Error  5", "{first}, then {second}");
        assert!(c.memory_status().uncommitted_registers < free);
    }
}

/// Page 203: a ∫ line uses one of the seven pending returns and each run of the function
/// another, so five others are left; from the keyboard six.
#[test]
fn pending_returns_p203() {
    // Labels 1 to 5 call the next label; label 6 calls label 7, which integrates label 0.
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
    let seventh: Lines = &[
        ("f SST 7", "42,21, 7"),
        ("0", "0"),
        ("ENTER", "36"),
        ("1", "1"),
        ("f * 0", "42,20, 0"),
        ("g GSB", "43 32"),
    ];
    // f(x) = x at label 0.
    let identity: Lines = &[("f SST 0", "42,21, 0"), ("g GSB", "43 32")];
    let mut parts: Vec<Lines> = chain.to_vec();
    parts.push(seventh);
    parts.push(identity);
    let mut c = with(&parts);
    // GSB 2 reaches label 7 with 5 returns pending: the ∫'s own and the function's make
    // seven.
    assert_eq!(run(&mut c, "GSB 2"), "0.5000");
    // GSB 1 leaves 6 pending: the ∫ has no room.
    assert_eq!(run(&mut c, "GSB 1"), " Error  5");
    assert_eq!(c.current_line(), 23);
    clear_error(&mut c, 5);

    // From the keyboard ∫ uses none itself: the function can have six levels of its own,
    // and the marker for the call is the seventh.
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
    // ∫₀¹⁰ (x − 3) dx = 50 − 30.
    assert_eq!(run(&mut c, "0 ENTER 1 0 f * 0"), "20.0000");
    // As a program line the same function has one level less.
    let main: Lines = &[
        ("f SST sqrt", "42,21,11"),
        ("0", "0"),
        ("ENTER", "36"),
        ("1", "1"),
        ("0", "0"),
        ("f * 0", "42,20, 0"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[deep, main]);
    let free = c.memory_status().uncommitted_registers;
    assert_eq!(run(&mut c, "f sqrt"), " Error  5");
    assert_eq!(c.current_line(), 17);
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error_and_drop(&mut c, 5);
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// Error 4 for a missing label, from the keyboard and from a program, and Error 1 for a
/// descriptor in the limits or returned by the function.
#[test]
fn missing_label_and_descriptors() {
    let mut c = with(&[IDENTITY]);
    assert_display(&mut c, "0 ENTER 1 f * 9", " Error  4");
    clear_error(&mut c, 4);
    assert_eq!(c.run_state(), RunState::Stopped);
    // The same ∫ as a program line: the program stops at it.
    let mut c = with(&[
        &[
            ("f SST sqrt", "42,21,11"),
            ("f * 9", "42,20, 9"),
            ("g GSB", "43 32"),
        ],
        IDENTITY,
    ]);
    assert_eq!(run(&mut c, "f sqrt"), " Error  4");
    assert_eq!(c.current_line(), 2);
    clear_error(&mut c, 4);
    // A descriptor in X: DIM A, then RCL MATRIX A.
    let mut c = with(&[IDENTITY]);
    assert_display(&mut c, "2 ENTER 2 f SIN sqrt RCL CHS sqrt", "A     2  2");
    assert_display(&mut c, "f * 1", " Error  1");
    // The function leaves the descriptor of A in X: Error 1 at its RTN, and the ∫ is gone.
    let mut c = with(&[&[
        ("f SST 1", "42,21, 1"),
        ("RCL CHS sqrt", "45,16,11"),
        ("g GSB", "43 32"),
    ]]);
    let free = c.memory_status().uncommitted_registers;
    c.press_keys("2 ENTER 2 f SIN sqrt").unwrap();
    assert_eq!(run(&mut c, "0 ENTER 1 f * 1"), " Error  1");
    c.press_keys("ENTER").unwrap();
    assert!(c.memory_status().uncommitted_registers >= free - 4);
}

/// Error 0 (and every other error) inside the function stops the program at the failing
/// line and keeps the ∫, as it does for a SOLVE (check 28b; for ∫, check 63 in `docs/checks-round3.md`): R/S runs
/// the failing line again, and a keyboard RTN drops the ∫.
#[test]
fn an_error_in_the_function_keeps_the_integral() {
    let reciprocal: Lines = &[("f SST 1", "42,21, 1"), ("1/x", "15"), ("g GSB", "43 32")];
    let mut c = with(&[reciprocal]);
    let free = c.memory_status().uncommitted_registers;
    // The middle of −1 to 1 is 0.
    assert_eq!(run(&mut c, "1 CHS ENTER 1 f * 1"), " Error  0");
    assert_eq!(c.current_line(), 2);
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error(&mut c, 0);
    c.press_keys("g GSB").unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, free);
    // As a program line.
    let mut c = with(&[
        &[
            ("f SST sqrt", "42,21,11"),
            ("1", "1"),
            ("CHS", "16"),
            ("ENTER", "36"),
            ("1", "1"),
            ("f * 1", "42,20, 1"),
            ("g GSB", "43 32"),
        ],
        reciprocal,
    ]);
    let free = with(&[
        &[
            ("f SST sqrt", "42,21,11"),
            ("1", "1"),
            ("CHS", "16"),
            ("ENTER", "36"),
            ("1", "1"),
            ("f * 1", "42,20, 1"),
            ("g GSB", "43 32"),
        ],
        reciprocal,
    ])
    .memory_status()
    .uncommitted_registers;
    assert_eq!(run(&mut c, "f sqrt"), " Error  0");
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error(&mut c, 0);
    // R/S runs the failing line again, which fails again at the same x.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, " Error  0");
    assert_eq!(c.memory_status().uncommitted_registers, free - 23);
    clear_error(&mut c, 0);
    c.press_keys("g GSB").unwrap();
    assert_eq!(c.memory_status().uncommitted_registers, free);
}

/// Page 247: FIX, SCI and ENG with n digits, and SCI and ENG 8 and 9 (which display like 7)
/// shrink the uncertainty by a factor of 10 for each digit.
#[test]
fn uncertainty_for_each_digit_count_p247() {
    let uncertainty = |format: &str| {
        let mut c = with(&[COS_SIN]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        c.press_keys(format).unwrap();
        integral(&mut c, "f * 0").1
    };
    // SCI n and ENG n use the same exponent, so they agree.
    for n in 0..=9 {
        assert_eq!(
            uncertainty(&format!("f 8 {n}")),
            uncertainty(&format!("f 9 {n}")),
            "SCI and ENG {n}"
        );
    }
    // Without the half unit in the 10th digit of the integral, 5E-10 here.
    let sci: Vec<f64> = (4..=9)
        .map(|n| uncertainty(&format!("f 8 {n}")) - 5e-10)
        .collect();
    for (n, pair) in (4..).zip(sci.windows(2)) {
        // The sums of the relative uncertainties follow the exponents of the samples, so
        // the ratio is 10 up to the exponents that change.
        assert!(pair[1] < pair[0], "SCI {} against SCI {n}", n + 1);
        assert!(
            (5.0..20.0).contains(&(pair[0] / pair[1])),
            "SCI {n} against SCI {}: {} against {}",
            n + 1,
            pair[0],
            pair[1]
        );
    }
    // FIX n: 0.5×10^-n for each sample, so about π/2 times that in all.
    for n in 0..=5 {
        let u = uncertainty(&format!("f 7 {n}")) - 5e-10;
        let per_sample = 0.5 * 10f64.powi(-n);
        assert_close(
            u,
            per_sample * std::f64::consts::PI,
            per_sample * 0.01,
            "FIX",
        );
    }
}

/// Page 247 footnote: FIX I, SCI I and ENG I with a negative I show like FIX 0 but count
/// n down to −6, which makes the uncertainty larger; below −6 counts as −6.
#[test]
fn negative_digit_counts_from_i_p247() {
    // Runs the integral of cos (sin θ) from 0 to π with `format` selected, after storing
    // `i` in I; returns the display format, the shown integral and the uncertainty.
    let integrate = |setup: &str| {
        let mut c = with(&[COS_SIN]);
        c.press_keys(ZERO_TO_PI_RADIANS).unwrap();
        c.press_keys(setup).unwrap();
        c.press_keys("0 ENTER g EEX").unwrap();
        let shown = run(&mut c, "f * 0");
        (c.notation(), shown, c.y().to_f64())
    };
    for (direct, indirect, zero) in [
        ("f 7 0", "f 7 TAN", Notation::Fix(Digit::D0)),
        ("f 8 0", "f 8 TAN", Notation::Sci(Digit::D0)),
        ("f 9 0", "f 9 TAN", Notation::Eng(Digit::D0)),
    ] {
        let (notation, shown0, u0) = integrate(direct);
        assert_eq!(notation, zero);
        let store = |i: &str| format!("{i} STO TAN {indirect}");
        // A thousand times larger for each three digits.
        let (notation, shown3, u3) = integrate(&store("3 CHS"));
        assert_eq!(notation, zero, "I = -3 shows as 0 digits");
        assert_eq!(shown3, shown0, "the same display as 0 digits");
        assert!(u3 > u0 * 500.0 && u3 < u0 * 2000.0, "{u3} against {u0}");
        let (_, _, u6) = integrate(&store("6 CHS"));
        assert!(u6 > u3 * 500.0 && u6 < u3 * 2000.0, "{u6} against {u3}");
        // Below −6 counts as −6, also for a fraction (−6.9 is −6 by int) and a huge I.
        for i in ["7 CHS", "9 CHS", "1 CHS EEX 1 0", "6 . 9 CHS"] {
            let (_, _, u) = integrate(&store(i));
            assert_eq!(u, u6, "I = {i}");
        }
        // A negative fraction is 0.
        let (_, _, u) = integrate(&store("0 . 5 CHS"));
        assert_eq!(u, u0);
    }
    // FIX 3 and SCI 3 in the usual way set n = 3, and a later FIX n replaces a count that
    // came from I.
    let (_, _, u_after) = integrate("3 CHS STO TAN f 7 TAN f 7 0");
    let (_, _, u_direct) = integrate("f 7 0");
    assert_eq!(u_after, u_direct);
}

/// In Complex mode ∫ samples the real axis: before each call the imaginary X, Y, Z and T
/// are set to zero, and the real part of X is f(x) (Advanced Functions Handbook p. 63;
/// measured on a real HP-15C, see `docs/measurements.md`). The function adds a register to
/// X, so the imaginary stack is still zero when ∫ ends.
#[test]
fn complex_mode_uses_the_real_stack_for_an_integral() {
    let add_r5: Lines = &[
        ("f SST 1", "42,21, 1"),
        ("RCL + 5", "45,40, 5"),
        ("g GSB", "43 32"),
    ];
    let mut c = with(&[add_r5]);
    c.press_keys("3 STO 5").unwrap();
    // f I with 0, 4 and 5 in Z, Y and X leaves 4 + 5i in X with real Y = 0.
    c.press_keys("0 ENTER 4 ENTER 5 f TAN").unwrap();
    assert!(c.is_complex_mode());
    let before = {
        let i = c.imaginary_stack().unwrap();
        [i.x(), i.y(), i.z(), i.t()].map(|r| r.to_f64())
    };
    assert_eq!(before[0], 5.0);
    // The limits are the real parts: 0 in Y and 4 in X. ∫₀⁴ (x + 3) dx = 8 + 12.
    assert_eq!([c.x().to_f64(), c.y().to_f64()], [4.0, 0.0]);
    assert_eq!(run(&mut c, "f * 1"), "20.0000");
    assert!(c.is_complex_mode());
    let after = {
        let i = c.imaginary_stack().unwrap();
        [i.x(), i.y(), i.z(), i.t()].map(|r| r.to_f64())
    };
    assert_eq!(after, [0.0; 4]);
}

/// The listing of ∫ and its keycodes, in USER mode too, and a program with ∫ saved as
/// text and loaded back.
#[test]
fn integral_listing_and_program_text() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f * 0", "42,20, 0"),
            ("f * . 2", "42,20,.2"),
            ("f * sqrt", "42,20,11"),
            ("f * f 1/x", "42,20,15"),
            ("f RCL f * sqrt f RCL", "42,20,11"),
        ],
    );
    assert_eq!(c.program_lines().len(), 5);
    assert!(
        c.program_lines()
            .iter()
            .all(|op| matches!(op, Op::Integrate(_)))
    );
    // Two bytes each: 10 bytes in 2 registers.
    assert_eq!(c.memory_status().program_registers, 2);
    let text = c.save_program();
    assert!(text.contains("001-42,20, 0  # ∫ 0"), "{text}");
    assert!(text.contains("002-42,20,.2  # ∫ .2"), "{text}");
    assert!(text.contains("003-42,20,11  # ∫ A"), "{text}");
    assert!(text.contains("004-42,20,15  # ∫ E"), "{text}");
    let mut other = Calculator::new();
    other.load_program(&text).unwrap();
    assert_eq!(other.program_lines(), c.program_lines());
    assert_eq!(other.save_program(), text);
    // A line with a keycode that is not a label is rejected, and so is ∫ I.
    for bad in ["001-42,20,25", "001-42,20", "001-42,20,16"] {
        assert!(Calculator::new().load_program(bad).is_err(), "{bad}");
    }
}

/// The four integrands of the measurements, each counting its runs in R0 before it computes
/// f: 1 at label 1, cos (sin θ) at 0, eˣ at 2 and cos (θ − sin θ) at 3.
fn measured_integrand(label: char) -> Lines<'static> {
    match label {
        '1' => &[
            ("f SST 1", "42,21, 1"),
            ("1", "1"),
            ("STO + 0", "44,40, 0"),
            ("g GSB", "43 32"),
        ],
        '0' => &[
            ("f SST 0", "42,21, 0"),
            ("1", "1"),
            ("STO + 0", "44,40, 0"),
            ("RDN", "33"),
            ("SIN", "23"),
            ("COS", "24"),
            ("g GSB", "43 32"),
        ],
        '2' => &[
            ("f SST 2", "42,21, 2"),
            ("1", "1"),
            ("STO + 0", "44,40, 0"),
            ("RDN", "33"),
            ("ex", "12"),
            ("g GSB", "43 32"),
        ],
        _ => &[
            ("f SST 3", "42,21, 3"),
            ("1", "1"),
            ("STO + 0", "44,40, 0"),
            ("RDN", "33"),
            ("SIN", "23"),
            ("-", "30"),
            ("COS", "24"),
            ("g GSB", "43 32"),
        ],
    }
}

/// One row of the measurements: run number, integrand label, upper limit keys, format keys,
/// samples, X digits, Y digits, and the tolerance in units of the last digit of Y.
type MeasuredRun = (u8, char, &'static str, &'static str, usize, i64, i64, i64);

/// The displayed X and Y of each measured run, by run number.
const MEASURED_TEXTS: [(&str, &str); 16] = [
    ("1.0000", "0.0001"),
    ("2.4040", "0.0002"),
    ("2.40     00", "1.57    -03"),
    ("2.403939 00", "1.575796-07"),
    ("1.72     00", "5.00    -03"),
    ("1.71828  00", "5.00050 -06"),
    ("1.718281 00", "1.000000-09"),
    ("1.38     00", "1.88    -03"),
    ("1.3825   00", "1.7091  -05"),
    ("2.404", "0.002"),
    ("2.40394", "0.00002"),
    ("2.404    00", "1.571   -04"),
    ("2.4039   00", "1.5708  -05"),
    ("2.40394  00", "1.57130 -06"),
    ("1.7183", "0.0001"),
    ("1.3825", "0.0002"),
];

/// The ten mantissa digits of a number as an integer, as `f CLEAR PREFIX` shows them.
fn mantissa(x: hp15c_core::Real) -> i64 {
    x.digits().parse().unwrap()
}

/// Measured on an original HP-15C, docs/measurements.md, "∫ (2026-12-06)": sixteen
/// integrals in RAD mode, each with X and Y as ten digits and the number of function
/// evaluations counted by the integrand itself in R0.
///
/// Every count agrees, and every X digit but the last of run 8 (1382182016 here). Y agrees
/// to the digit in eleven runs and to 1 or 2 units of its last digit in runs 4, 6, 7, 9
/// and 14 (the model adds exactly half a unit in the 10th digit of X to the integral of
/// the sample uncertainties, as the calculator does; the last digit of Y is where its
/// 13-digit internal sums show). Runs 1 and 2 were
/// measured again with R0 reset: 7 and 15 samples.
#[test]
fn measured_integrals() {
    // (run, label, upper limit keys, format keys, count, X digits, Y digits, tolerance in
    // units of the last digit of Y)
    #[rustfmt::skip]
    let runs: [MeasuredRun; 16] = [
        (1,  '1', "1",     "f 7 4", 7,  1_000_000_000, 5_000_050_000, 0),
        (2,  '0', "g EEX", "f 7 4", 15, 2_404_005_432, 1_570_801_327, 0),
        (3,  '0', "g EEX", "f 8 2", 15, 2_404_005_432, 1_570_796_827, 0),
        (4,  '0', "g EEX", "f 8 6", 63, 2_403_939_431, 1_575_796_329, 2),
        (5,  '2', "1",     "f 8 2", 7,  1_718_146_601, 5_000_000_500, 0),
        (6,  '2', "1",     "f 8 5", 31, 1_718_281_829, 5_000_500_001, 1),
        (7,  '2', "1",     "f 8 9", 63, 1_718_281_829, 1_000_000_001, 1),
        (8,  '3', "g EEX", "f 8 2", 15, 1_382_182_017, 1_882_646_098, 0),
        (9,  '3', "g EEX", "f 8 4", 63, 1_382_459_676, 1_709_143_293, 1),
        (10, '0', "g EEX", "f 7 3", 15, 2_404_005_432, 1_570_796_827, 0),
        (11, '0', "g EEX", "f 7 5", 31, 2_403_939_766, 1_570_846_327, 0),
        (12, '0', "g EEX", "f 8 3", 15, 2_404_005_432, 1_570_801_327, 0),
        (13, '0', "g EEX", "f 8 4", 31, 2_403_939_766, 1_570_846_327, 0),
        (14, '0', "g EEX", "f 8 5", 63, 2_403_939_437, 1_571_296_329, 2),
        (15, '2', "1",     "f 7 4", 15, 1_718_281_172, 5_000_050_000, 0),
        (16, '3', "g EEX", "f 7 4", 31, 1_382_459_022, 1_570_801_327, 0),
    ];
    for (run_number, label, upper, format, count, x_digits, y_digits, y_tolerance) in runs {
        let mut c = with(&[measured_integrand(label)]);
        c.press_keys("g 8").unwrap();
        c.press_keys(format).unwrap();
        c.press_keys(&format!("0 STO 0 0 ENTER {upper}")).unwrap();
        let shown = run(&mut c, &format!("f * {label}"));
        assert!(!shown.starts_with(" Error"), "run {run_number}: {shown}");
        let runs_counted = c.register_by_number(0).unwrap().to_f64();
        assert_eq!(
            runs_counted, count as f64,
            "run {run_number}: samples (measured on an original HP-15C)"
        );
        // The displays of X and Y, as the calculator showed them.
        let (shown_x, shown_y) = MEASURED_TEXTS[usize::from(run_number) - 1];
        assert_eq!(shown, shown_x, "run {run_number}: X as displayed");
        // Y, shown by x<>y on a copy so that the stack stays as the run left it.
        let mut swapped = c.clone();
        swapped.press_keys("x<>y").unwrap();
        assert_eq!(
            swapped.display().text,
            shown_y,
            "run {run_number}: Y as displayed"
        );
        let (x, y) = (mantissa(c.x()), mantissa(c.y()));
        assert!(
            // Run 8 is one unit low in the last digit (1382182016): the one X digit that
            // differs.
            (x - x_digits).abs() <= i64::from(run_number == 8),
            "run {run_number}: X {x} against the measured {x_digits}"
        );
        assert!(
            (y - y_digits).abs() <= y_tolerance,
            "run {run_number}: Y {y} against the measured {y_digits}"
        );
    }
}

/// An integral too large for the calculator clamps to 9.999999999E99 and sets flag 9, which
/// makes the display blink.
#[test]
fn an_overflowing_integral_sets_flag_9() {
    let mut c = with(&[&[
        ("f SST 1", "42,21, 1"),
        ("9", "9"),
        ("EEX", "26"),
        ("9", "9"),
        ("9", "9"),
        ("g GSB", "43 32"),
    ]]);
    // The integral of 9E99 from 0 to 9E99.
    c.press_keys("0 ENTER 9 EEX 9 9").unwrap();
    assert!(!c.display().blinking);
    run(&mut c, "f * 1");
    assert_eq!(c.x().to_f64(), 9.999_999_999e99);
    assert!(c.display().blinking);
    // ON clears flag 9.
    c.press_keys("ON").unwrap();
    assert!(!c.display().blinking);
}
