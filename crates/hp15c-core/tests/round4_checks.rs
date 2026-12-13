//! Readings from an original HP-15C (2026-12-13, round 4, `docs/checks-round4.md`): digit
//! entry with leading zeros and CHS on zero (checks 69, 82, 88, 89), SST through a SOLVE
//! and on digit lines (checks 72, 83, 99) and writes to a matrix in LU form (checks 76,
//! 90 to 98). Check 99 shows that SST goes on with a number a program line started.

mod common;

use common::assert_display;
use hp15c_core::{Calculator, Key, MatrixName};

/// Presses `keys` one at a time and returns the display after each.
fn displays(calc: &mut Calculator, keys: &str) -> Vec<String> {
    keys.split_whitespace()
        .map(|key| {
            calc.press_keys(key).unwrap();
            calc.display().text
        })
        .collect()
}

/// Checks 88 and 82: leading zeros are kept and count towards the 10 digits.
#[test]
fn leading_zeros_are_kept() {
    let mut c = Calculator::new();
    assert_eq!(
        displays(&mut c, "0 0 0 0 1 2 3 4 5 6 7 8 ENTER"),
        [
            "0",
            "00",
            "000",
            "0,000",
            "00,001",
            "000,012",
            "0,000,123",
            "00,001,234",
            "000,012,345",
            "0,000,123,456",
            "0,000,123,456",
            "0,000,123,456",
            "123,456.0000",
        ]
    );
    let mut c = Calculator::new();
    assert_display(&mut c, "0 5", "05");
    assert_display(&mut c, "ENTER", "5.0000");
    // `0 0 EEX` and `. EEX` give a mantissa of 1.
    for keys in ["0 0 EEX", ". EEX"] {
        let mut c = Calculator::new();
        assert_display(&mut c, keys, "1       00");
    }
}

/// Check 89: CHS on a zero being keyed in is ignored, and no sign comes back.
#[test]
fn chs_on_a_zero_entry_is_ignored() {
    let mut c = Calculator::new();
    assert_eq!(
        displays(&mut c, "0 CHS 5 ENTER"),
        ["0", "0", "05", "5.0000"]
    );
    let mut c = Calculator::new();
    assert_eq!(
        displays(&mut c, "0 CHS EEX 5 ENTER"),
        ["0", "0", "1       00", "1       05", "100,000.0000"]
    );
    assert_eq!(c.x().to_f64(), 100_000.0);
    // On a zero in X that is not being keyed in, the result is a plain zero.
    let mut c = Calculator::new();
    assert_display(&mut c, "0 ENTER CHS", "0.0000");
    // Unverified: backspacing a negative number down to zero drops the sign.
    let mut c = Calculator::new();
    assert_display(&mut c, "0 1 CHS", "-01");
    assert_display(&mut c, "BSP", "0");
    assert_display(&mut c, "5", "05");
}

/// (x² − 4) with a SOLVE at label 5: the program of check 72.
fn solve_program() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("g R/S f SST 5 f / 6 g GSB f SST 6 g sqrt 4 - g GSB g R/S")
        .unwrap();
    c.press_keys("1 ENTER 3 GTO 5").unwrap();
    assert_eq!(c.display().text, "3.0000");
    c
}

/// The line SST shows while held, then the display after the release.
fn sst(c: &mut Calculator) -> (String, String) {
    c.hold(Key::Sst);
    let line = c.display().text;
    c.release();
    (line, c.display().text)
}

/// Check 72: SST through a SOLVE, line by line, and check 83: R/S after it.
#[test]
fn single_step_through_a_solve() {
    let mut c = solve_program();
    let expected = [
        ("001-42,21, 5", "3.0000"),
        ("002-42,10, 6", "1.0000"),
        ("005- 43 11", "1.0000"),
        ("006-     4", "4"),
        ("007-    30", "-3.0000"),
        ("008- 43 32", "3.0000"),
        ("004-42,21, 6", "3.0000"),
        ("005- 43 11", "9.0000"),
    ];
    for (line, display) in expected {
        assert_eq!(sst(&mut c), (line.to_string(), display.to_string()));
    }
    c.press_keys("R/S").unwrap();
    common::run_to_stop(&mut c);
    assert_eq!(c.display().text, "2.0000");
}

/// Check 72, step 4: SST on a digit line leaves the entry open, so a digit key goes on
/// with the number and R/S ends it.
#[test]
fn sst_on_a_digit_line_leaves_the_entry_open() {
    let mut c = solve_program();
    for _ in 0..4 {
        sst(&mut c);
    }
    assert_eq!(c.display().text, "4");
    c.press_keys("2").unwrap();
    assert_eq!(c.display().text, "42");
}

/// Check 99: SST goes on with a number that a program line started,
/// and still ends one keyed in at the keyboard.
#[test]
fn sst_continues_a_number_a_program_line_started() {
    let mut c = Calculator::new();
    c.press_keys("g R/S f SST 4 1 2 + g GSB g R/S 5 ENTER GTO 4")
        .unwrap();
    assert_eq!(c.display().text, "5.0000");
    let shown: Vec<_> = (0..4).map(|_| sst(&mut c).1).collect();
    assert_eq!(shown, ["5.0000", "1", "12", "17.0000"]);
}

/// A number keyed in at the keyboard is ended by SST before the
/// digit line runs.
#[test]
fn sst_ends_a_number_keyed_in_at_the_keyboard() {
    let mut c = Calculator::new();
    c.press_keys("g R/S f SST 4 1 2 + g GSB g R/S GTO 4 SST 9")
        .unwrap();
    assert_eq!(c.display().text, "9");
    // The 9 is ended before the line `1` runs, which starts a new number.
    assert_eq!(sst(&mut c).1, "1");
    assert_eq!(c.y().to_f64(), 9.0);
    // The number of the program line is the one the next SST continues.
    assert_eq!(sst(&mut c).1, "12");
}

/// A = rows (1, 2), (3, 4) in a 2 x 2, with its LU form in B (check 76 and the like).
fn lu_2x2() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys(
        "2 ENTER 2 f SIN sqrt f CHS 1 f RCL 1 STO sqrt 2 STO sqrt 3 STO sqrt 4 STO sqrt f RCL",
    )
    .unwrap();
    c.press_keys("f EEX ex RCL CHS sqrt f CHS 9").unwrap();
    c
}

/// A = rows (1, 2, 3), (4, 5, 6), (7, 8, 10) with its LU form in B (check 92).
fn lu_3x3() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 3 f SIN sqrt f CHS 1 f RCL").unwrap();
    for v in ["1", "2", "3", "4", "5", "6", "7", "8", "1 0"] {
        c.press_keys(&format!("{v} STO sqrt")).unwrap();
    }
    c.press_keys("f RCL f EEX ex RCL CHS sqrt f CHS 9").unwrap();
    c
}

const RCL_B: &str = "RCL CHS ex";
const DET: &str = "f CHS 9";

/// Checks 76, 90 to 92 and 94: only a write to element (2, 2) clears the LU mark, for
/// every kind of write.
#[test]
fn only_a_write_to_2_2_clears_the_lu_mark() {
    let writes_2x2 = [(1, 1), (1, 2), (2, 1), (2, 2)];
    for (row, column) in writes_2x2 {
        for keys in [
            "5 ENTER {r} ENTER {c} STO g ex",
            "{x} ENTER {r} ENTER {c} STO g ex",
            "0 ENTER {r} ENTER {c} STO g ex",
            "{r} STO 0 {c} STO 1 5 STO ex",
            "{r} STO 0 {c} STO 1 5 STO + ex",
            "{r} STO 0 {c} STO 1 f 4 ex",
            "{r} STO 0 {c} STO 1 f 6 ex",
        ] {
            let mut c = lu_2x2();
            let keys = keys
                .replace("{r}", &row.to_string())
                .replace("{c}", &column.to_string())
                .replace("{x}", "3");
            c.press_keys(&keys).unwrap();
            let is_lu = c.matrix(MatrixName::B).is_lu();
            assert_eq!(
                is_lu,
                (row, column) != (2, 2),
                "{keys} at ({row}, {column})"
            );
            c.press_keys(RCL_B).unwrap();
            let shown = if is_lu { "b--   2   2" } else { "b     2   2" };
            assert_eq!(c.display().text, shown, "{keys}");
        }
    }
    for row in 1..=3 {
        for column in 1..=3 {
            let mut c = lu_3x3();
            c.press_keys(&format!("5 ENTER {row} ENTER {column} STO g ex"))
                .unwrap();
            assert_eq!(
                c.matrix(MatrixName::B).is_lu(),
                (row, column) != (2, 2),
                "({row}, {column})"
            );
        }
    }
}

/// USER-mode STO writes the element R0, R1 points at (check 76).
#[test]
fn a_user_mode_store_follows_the_same_rule() {
    let mut c = lu_2x2();
    c.press_keys("1 STO 0 1 STO 1 f RCL 5 STO ex f RCL")
        .unwrap();
    assert!(c.matrix(MatrixName::B).is_lu());
}

/// Check 93: storing B(1, 1) back loses the row exchange; B(2, 1) and B(1, 2) keep it.
#[test]
fn storing_b11_back_loses_the_row_exchange_in_a_2x2() {
    for (r, k, det) in [(1, 1, "2.0000"), (2, 1, "-2.0000"), (1, 2, "-2.0000")] {
        let mut c = lu_2x2();
        c.press_keys(&format!("{r} STO 0 {k} STO 1 RCL ex STO ex"))
            .unwrap();
        c.press_keys(&format!("{RCL_B} {DET}")).unwrap();
        assert_eq!(c.display().text, det, "({r}, {k})");
    }
}

/// Check 95: in the 3 x 3 form, B(1, 1) back gives 3, check 97's B(3, 3) is a known limit.
#[test]
fn storing_b11_back_loses_the_row_exchange_in_a_3x3() {
    let mut c = lu_3x3();
    assert_display(&mut c, "RCL CHS ex", "b--   3   3");
    assert_display(&mut c, "1 STO 0 1 STO 1 RCL ex STO ex", "7.0000");
    c.press_keys(&format!("{RCL_B} {DET}")).unwrap();
    assert_eq!(c.display().text, "3.0000");
    // Storing B(3, 3) back keeps both exchanges: the real calculator shows 3.0000
    // (check 97), which is a known limit that this does not model.
    let mut c = lu_3x3();
    c.press_keys("3 STO 0 3 STO 1 RCL ex STO ex").unwrap();
    c.press_keys(&format!("{RCL_B} {DET}")).unwrap();
    assert_eq!(c.display().text, "-3.0000");
}

/// Check 98: −3 stored in B(1, 1) of a form without exchanges is an ordinary number.
#[test]
fn a_negative_number_on_the_diagonal_is_ordinary() {
    let mut c = Calculator::new();
    c.press_keys(
        "2 ENTER 2 f SIN sqrt f CHS 1 f RCL 3 STO sqrt 4 STO sqrt 1 STO sqrt 2 STO sqrt f RCL",
    )
    .unwrap();
    c.press_keys("f EEX ex RCL CHS sqrt").unwrap();
    assert_display(&mut c, "f CHS 9", "2.0000");
    assert_display(&mut c, "3 ENTER 1 ENTER 1 STO g ex", "3.0000");
    assert_display(&mut c, RCL_B, "b--   2   2");
    assert_display(&mut c, DET, "2.0000");
    c.press_keys("RCL CHS sqrt f CHS 9").unwrap();
    assert_display(&mut c, "3 CHS ENTER 1 ENTER 1 STO g ex", "-3.0000");
    assert_display(&mut c, RCL_B, "b--   2   2");
    assert_display(&mut c, DET, "-2.0000");
}

/// Check 96: a 1 x 1 result of MATRIX 9 is an ordinary matrix.
#[test]
fn a_1x1_matrix_is_never_an_lu_form() {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 1 f SIN sqrt 5 ENTER 1 ENTER 1 STO g sqrt f EEX ex RCL CHS sqrt")
        .unwrap();
    assert_display(&mut c, "f CHS 9", "5.0000");
    assert_display(&mut c, RCL_B, "b     1   1");
    assert!(!c.matrix(MatrixName::B).is_lu());
    // Division by a 1 x 1 matrix leaves it ordinary too.
    c.press_keys("RCL CHS sqrt RCL CHS ex /").unwrap();
    assert!(!c.matrix(MatrixName::A).is_lu());
    assert!(!c.matrix(MatrixName::B).is_lu());
}

/// *Unverified*: a 0 stored on a diagonal element other than (2, 2) keeps the LU form and
/// leaves a zero pivot, so 1/x and MATRIX 9 on it give Error 0 and 0.0000.
#[test]
fn a_zero_pivot_written_into_an_lu_form_is_error_0() {
    let mut c = lu_2x2();
    assert_display(&mut c, "0 ENTER 1 ENTER 1 STO g ex", "0.0000");
    assert!(c.matrix(MatrixName::B).is_lu());
    assert_display(&mut c, "RCL CHS ex 1/x", "Error 0");
    c.press_keys("ON").unwrap();
    assert_display(&mut c, "RCL CHS ex f CHS 9", "0.0000");
}
