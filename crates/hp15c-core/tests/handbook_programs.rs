//! Programs from Sections 6 to 10 of the HP-15C Owner's Handbook, keyed in in P/R mode
//! with their listings checked and then run. Page numbers are the printed ones.
//!
//! The can program (pp. 71-75) and its edit (pp. 83-86) are in `handbook_m3.rs`.

mod common;

use common::{assert_display, key_in_program, run_pauses, run_to_stop};
use hp15c_core::Calculator;

/// Runs the program that `keys` start, to its end, and asserts the display afterwards.
#[track_caller]
fn run_and_check(calc: &mut Calculator, keys: &str, expected: &str) {
    calc.press_keys(keys)
        .unwrap_or_else(|e| panic!("bad key sequence `{keys}`: {e}"));
    run_to_stop(calc);
    assert_eq!(calc.display().text, expected, "after running `{keys}`");
}

/// Problem 1, the sound level (p. 81): 3 km gives 78.5606.
#[test]
fn sound_level_problem() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST 10x", "42,21,13"),
            ("3", "3"),
            (".", "48"),
            ("2", "2"),
            ("/", "10"),
            ("g 10x", "43 13"),
            ("2", "2"),
            ("0", "0"),
            ("*", "20"),
            ("CHS", "16"),
            ("1", "1"),
            ("3", "3"),
            ("8", "8"),
            ("+", "40"),
            ("g GSB", "43 32"),
        ],
    );
    run_and_check(&mut c, "3 0 0 0 f 10x", "78.5606");
}

/// Problem 2, the tomato (p. 81): the program stops twice for data and gives -5.1804.
#[test]
fn tomato_problem() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST yx", "42,21,14"),
            (".", "48"),
            ("9", "9"),
            ("4", "4"),
            ("ENTER", "36"),
            ("R/S", "31"),
            ("ENTER", "36"),
            ("R/S", "31"),
            ("/", "10"),
            ("g 1/x", "43 15"),
            ("g GSB", "43 32"),
        ],
    );
    c.press_keys("f yx").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "0.9400");
    run_and_check(&mut c, "2 0 5 R/S", "205.0000");
    run_and_check(&mut c, "2 3 0 R/S", "-5.1804");
}

/// Problem 1, the future value (pp. 87-88), then the same program edited for 8%.
#[test]
fn future_value_problem_and_edit() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST . 1", "42,21,.1"),
            ("f 7 2", "42, 7, 2"),
            ("1", "1"),
            (".", "48"),
            ("0", "0"),
            ("7", "7"),
            ("5", "5"),
            ("x<>y", "34"),
            ("yx", "14"),
            ("*", "20"),
            ("g GSB", "43 32"),
        ],
    );
    run_and_check(&mut c, "1 0 0 0 ENTER 5 GSB . 1", "1,435.63");
    run_and_check(&mut c, "2 3 0 0 ENTER 4 GSB . 1", "3,071.58");

    // 1.075 becomes 1.08: delete the 5 and the 7, and insert an 8 after the 0.
    assert_display(&mut c, "g R/S GTO CHS 0 0 7", "007-       5");
    assert_display(&mut c, "BSP", "006-       7");
    assert_display(&mut c, "BSP", "005-       0");
    assert_display(&mut c, "8", "006-       8");
    c.press_keys("g R/S").unwrap();
    run_and_check(&mut c, "5 0 0 ENTER 4 GSB . 1", "680.24");
    run_and_check(&mut c, "2 0 0 0 ENTER 1 0 GSB . 1", "4,317.85");
}

/// Problem 2, the chord (p. 88): 30 degrees and r = 25 give 12.9410.
#[test]
fn chord_length_problem() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 7", "43  7"),
            ("f 7 4", "42, 7, 4"),
            ("2", "2"),
            ("*", "20"),
            ("x<>y", "34"),
            ("2", "2"),
            ("/", "10"),
            ("SIN", "23"),
            ("*", "20"),
            ("g GSB", "43 32"),
        ],
    );
    run_and_check(&mut c, "3 0 ENTER 2 5 f sqrt", "12.9410");
}

/// Problem 2 continued (p. 89): the chord program extended to show the arc length too.
/// The two PSEs show the chord, and the arc length is the result.
#[test]
fn chord_and_arc_problem() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 7", "43  7"),
            ("f 7 4", "42, 7, 4"),
            ("STO 0", "44  0"),
            ("2", "2"),
            ("*", "20"),
            ("x<>y", "34"),
            ("STO 1", "44  1"),
            ("2", "2"),
            ("/", "10"),
            ("SIN", "23"),
            ("*", "20"),
            ("f R/S", "42 31"),
            ("f R/S", "42 31"),
            ("RCL 0", "45  0"),
            ("RCL 1", "45  1"),
            ("f 3", "42  3"),
            ("*", "20"),
            ("g GSB", "43 32"),
        ],
    );
    for (theta_r, chord, arc) in [
        ("4 5 ENTER 5 0", "38.2683", "39.2699"),
        ("9 0 ENTER 1 0 0", "141.4214", "157.0796"),
        ("2 7 0 ENTER 1 0 0", "141.4214", "471.2389"),
    ] {
        c.press_keys(&format!("{theta_r} f sqrt")).unwrap();
        assert_eq!(run_pauses(&mut c), [chord, chord]);
        assert_eq!(c.display().text, arc);
    }
}

/// The radioisotope decay program with its loop and conditional test (pp. 93-94).
#[test]
fn isotope_decay_program() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("RCL 0", "45  0"),
            ("f R/S", "42 31"),
            ("8", "8"),
            ("/", "10"),
            ("CHS", "16"),
            ("2", "2"),
            ("x<>y", "34"),
            ("yx", "14"),
            ("RCL * 1", "45,20, 1"),
            ("f R/S", "42 31"),
            ("RCL 2", "45  2"),
            ("g - 9", "43,30, 9"),
            ("g GSB", "43 32"),
            ("3", "3"),
            ("STO + 0", "44,40, 0"),
            ("GTO sqrt", "22 11"),
        ],
    );
    c.press_keys("2 STO 0 1 0 0 STO 1 5 0 STO 2 f sqrt")
        .unwrap();
    let decay = [
        "2.0000", "84.0896", "5.0000", "64.8420", "8.0000", "50.0000",
    ];
    assert_eq!(run_pauses(&mut c), decay);
    assert_eq!(c.display().text, "50.0000");

    // The revision with a DSE loop counter in R2 and a line number in I (pp. 113-114).
    assert_display(&mut c, "g R/S GTO CHS 0 1 3", "013-43,30, 9");
    assert_display(&mut c, "BSP BSP", "011-   42 31");
    assert_display(&mut c, "f 5 2", "012-42, 5, 2");
    assert_display(&mut c, "GTO TAN", "013-   22 25");
    c.press_keys("g R/S").unwrap();
    assert_display(&mut c, "2 STO 0", "2.0000");
    assert_display(&mut c, "1 0 0 STO 1", "100.0000");
    assert_display(&mut c, "3 . 0 0 0 0 0 1 STO 2", "3.0000");
    assert_display(&mut c, "1 5 CHS STO TAN", "-15.0000");
    c.press_keys("f sqrt").unwrap();
    assert_eq!(run_pauses(&mut c), decay);
    assert_eq!(c.display().text, "50.0000");
}

/// The payment-timing program with flag 0 (pp. 95-97): P = 250, n = 48, i = 0.005.
#[test]
fn annuity_flag_program() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST ex", "42,21,12"),
            ("g 5 0", "43, 5, 0"),
            ("GTO 1", "22  1"),
            ("f SST 1/x", "42,21,15"),
            ("g 4 0", "43, 4, 0"),
            ("f SST 1", "42,21, 1"),
            ("STO 1", "44  1"),
            ("1", "1"),
            ("+", "40"),
            ("x<>y", "34"),
            ("CHS", "16"),
            ("yx", "14"),
            ("CHS", "16"),
            ("1", "1"),
            ("+", "40"),
            ("RCL / 1", "45,10, 1"),
            ("*", "20"),
            ("g 6 0", "43, 6, 0"),
            ("g GSB", "43 32"),
            ("RCL 1", "45  1"),
            ("1", "1"),
            ("+", "40"),
            ("*", "20"),
            ("g GSB", "43 32"),
        ],
    );
    let entries = "2 5 0 ENTER 4 8 ENTER . 0 0 5";
    run_and_check(&mut c, &format!("{entries} f ex"), "10,698.3049");
    run_and_check(&mut c, &format!("{entries} f 1/x"), "10,645.0795");
}

/// The Celsius or Kelvin input flag (p. 99). The Handbook gives only the fragment, with
/// no numbers, so this closes it with a return and checks that Celsius gains 273.
#[test]
fn celsius_or_kelvin_flag() {
    let mut c = Calculator::new();
    c.press_keys("g R/S f RDN").unwrap();
    c.press_keys("f SST 10x g 5 7 GTO 1 f SST yx g 4 7 f SST 1 g 6 7 GTO 2 2 7 3 + f SST 2 g GSB")
        .unwrap();
    c.press_keys("g R/S").unwrap();
    run_and_check(&mut c, "2 7 f 10x", "300.0000");
    run_and_check(&mut c, "3 0 0 f yx", "300.0000");
}

/// The secant slope program (pp. 102-103) with its 18 numbered lines, and its three
/// answers. The Handbook prints no keycodes for it, so they are the ones the listing
/// rules give; the line numbers and the keys are the Handbook's.
#[test]
fn secant_slope_listing_and_answers() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST 9", "42,21, 9"),
            ("g 8", "43  8"),
            ("STO 0", "44  0"),
            ("x<>y", "34"),
            ("STO - 0", "44,30, 0"),
            ("GSB . 3", "32 .3"),
            ("CHS", "16"),
            ("x<>y", "34"),
            ("GSB . 3", "32 .3"),
            ("+", "40"),
            ("RCL / 0", "45,10, 0"),
            ("g GSB", "43 32"),
            ("f SST . 3", "42,21,.3"),
            ("g sqrt", "43 11"),
            ("g ENTER", "43 36"),
            ("SIN", "23"),
            ("-", "30"),
            ("g GSB", "43 32"),
        ],
    );
    for (keys, slope) in [
        ("0 . 5 2 ENTER 1 . 2 5", "1.1507"),
        ("1 CHS ENTER 1", "-0.8415"),
        ("0 . 8 1 ENTER 0 . 9 8", "1.1652"),
    ] {
        run_and_check(&mut c, &format!("{keys} GSB 9"), slope);
    }
}

/// The FIX display-format program (pp. 114-115): the loop shows 9 down to 0 decimals.
#[test]
fn display_format_control_program() {
    let mut c = Calculator::new();
    c.press_keys("g R/S f RDN").unwrap();
    c.press_keys(
        "f SST ex 9 STO TAN f SST 0 f 7 TAN RCL TAN f R/S f 5 TAN GTO 0 g - 1 GTO 0 g GSB",
    )
    .unwrap();
    assert_eq!(c.program_lines().len(), 12);
    c.press_keys("g R/S f ex").unwrap();
    assert_eq!(
        run_pauses(&mut c),
        [
            "9.000000000",
            "8.00000000",
            "7.0000000",
            "6.000000",
            "5.00000",
            "4.0000",
            "3.000",
            "2.00",
            "1.0",
            "0.",
        ]
    );
    assert_eq!(c.display().text, "0.");
}
