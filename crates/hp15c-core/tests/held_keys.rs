//! Held keys: `Calculator::hold`, `release` and `hold_timeout`.
//!
//! Readings from an original HP-15C (hardware checks 84 to 86) and the Owner's Handbook,
//! and for the rest the original firmware run in a simulator. Inferred, not measured: the
//! radix mark in the element text.

mod common;

use common::Numbers;
use hp15c_core::{Calculator, Key, MatrixName, RunState, StackRegister, Value};

/// A dimensioned 2 x 3 with R0 = R1 = 1.
fn matrix_a_2x3() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("2 ENTER 3 f SIN sqrt 1 STO 0 1 STO 1")
        .unwrap();
    c
}

/// A = [[1, 2], [3, 4]], B = the identity and C the result matrix, with RCL MATRIX A and
/// RCL MATRIX B leaving A in Y and B in X.
fn a_and_b_in_the_stack() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("2 ENTER 2 f SIN sqrt 2 ENTER 2 f SIN ex")
        .unwrap();
    c.press_keys("1 STO 0 1 STO 1 f RCL").unwrap(); // USER on
    c.press_keys("1 STO sqrt 2 STO sqrt 3 STO sqrt 4 STO sqrt")
        .unwrap();
    c.press_keys("1 STO 0 1 STO 1").unwrap();
    c.press_keys("1 STO ex 0 STO ex 0 STO ex 1 STO ex").unwrap();
    c.press_keys("f RCL").unwrap(); // USER off
    c.press_keys("f EEX 10x").unwrap(); // RESULT C
    c.press_keys("RCL CHS sqrt RCL CHS ex").unwrap();
    c
}

/// Check 85: an ordinary key acts on key-down.
#[test]
fn an_ordinary_key_acts_at_hold() {
    let mut c = Calculator::new();
    c.press_keys("5 ENTER 4").unwrap();
    c.hold(Key::Add);
    assert_eq!(c.display().text, "9.0000");
    assert!(c.is_held());
    c.release();
    assert!(!c.is_held());
    assert_eq!(c.display().text, "9.0000");
    assert_eq!(c.x().to_f64(), 9.0);
}

#[test]
fn release_with_nothing_held_does_nothing() {
    let mut c = Calculator::new();
    c.press_keys("5 ENTER 4").unwrap();
    let before = c.clone();
    c.release();
    c.hold_timeout();
    assert_eq!(c, before);
}

/// Check 84 and Handbook p. 60: the 10 digits of pi, and no sign for a negative X.
#[test]
fn clear_prefix_held_shows_the_mantissa_without_a_sign() {
    let mut c = Calculator::new();
    c.press_keys("g EEX f").unwrap(); // pi, then the f prefix
    c.hold(Key::Backspace);
    assert_eq!(c.display().text, "3141592654");
    c.release();
    assert_eq!(c.display().text, "3.1416");

    c.press_keys("CHS f").unwrap();
    c.hold(Key::Backspace);
    assert_eq!(c.display().text, "3141592654");
    c.release();
    assert_eq!(c.display().text, "-3.1416");
}

#[test]
fn a_pressed_clear_prefix_shows_the_mantissa_until_the_next_key() {
    let mut c = Calculator::new();
    c.press_keys("1 2 3 f BSP").unwrap();
    assert_eq!(c.display().text, "1230000000");
    // A release with no key held does not end it.
    c.release();
    assert_eq!(c.display().text, "1230000000");
    // It ended digit entry and kept stack lift: the next digit starts a new X.
    c.press_keys("4").unwrap();
    assert_eq!(c.display().text, "4");
    assert_eq!(c.y().to_f64(), 123.0);
}

/// Handbook p. 60 for MEM: shown while the key is held.
#[test]
fn memory_status_shows_while_held_and_after_press() {
    let mut c = Calculator::new();
    c.press_keys("7 g").unwrap();
    c.hold(Key::Rcl);
    let status = c.memory_status().to_string();
    assert_eq!(c.display().text, status);
    c.release();
    assert_eq!(c.display().text, "7.0000");

    // `press` keeps it until the next key.
    c.press_keys("g RCL").unwrap();
    assert_eq!(c.display().text, status);
    c.press_keys("ENTER").unwrap();
    assert_eq!(c.display().text, "7.0000");
}

/// Handbook p. 124: imaginary X while `(i)` is held.
#[test]
fn imaginary_x_shows_while_held_and_after_press() {
    let mut c = Calculator::new();
    c.press_keys("2 ENTER 3 f TAN f").unwrap(); // 2 + 3i
    assert_eq!(c.display().text, "2.0000");
    c.hold(Key::Cos);
    assert_eq!(c.display().text, "3.0000");
    c.release();
    assert_eq!(c.display().text, "2.0000");

    c.press_keys("f COS").unwrap();
    assert_eq!(c.display().text, "3.0000");
    c.press_keys("ENTER").unwrap();
    assert_eq!(c.display().text, "2.0000");
}

/// A program LBL A, 2, x, RTN, as in the `Calculator::step` example.
fn program_with_label_a() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("g R/S f SST sqrt 2 * g GSB g R/S").unwrap();
    c
}

/// Handbook p. 83: after GTO A, holding SST shows line 001 (`LBL A`) and releasing runs it.
#[test]
fn sst_held_shows_the_line_and_release_runs_it() {
    let mut c = program_with_label_a();
    c.press_keys("5 GTO sqrt").unwrap();
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "001-42,21,11");
    assert_eq!(c.run_state(), RunState::Stopped);
    c.release();
    // Line 001 ran; the next SST shows line 002, the digit 2.
    assert_eq!(c.display().text, "5.0000");
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "002-     2");
    assert_eq!(c.x().to_f64(), 5.0);
    c.release();
    assert_eq!(c.x().to_f64(), 2.0);
    assert_eq!(c.y().to_f64(), 5.0);
}

/// From line 000 SST runs line 001, so that is the line it shows.
#[test]
fn sst_from_line_000_shows_line_001() {
    let mut c = program_with_label_a();
    c.press_keys("f RDN").unwrap(); // CLEAR PRGM in Run mode: back to line 000
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "001-42,21,11");
    c.release();
}

/// A held SST has no time limit: it still runs on release after the timeout.
#[test]
fn sst_still_runs_after_the_timeout() {
    let mut c = program_with_label_a();
    c.press_keys("5 GTO sqrt").unwrap();
    c.hold(Key::Sst);
    c.hold_timeout();
    assert_eq!(c.display().text, "001-42,21,11");
    c.release();
    c.hold(Key::Sst);
    c.release();
    assert_eq!(c.x().to_f64(), 2.0);
}

/// Check 86: USER mode, `7 STO`, then A held shows the element.
#[test]
fn user_sto_of_a_matrix_letter_waits_for_the_release() {
    let mut c = matrix_a_2x3();
    c.press_keys("f RCL 7 STO").unwrap(); // USER, 7, STO
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A  1,1");
    assert_eq!(c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 0.0);
    c.release();
    assert_eq!(c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 7.0);
    assert_eq!(c.display().text, "7.0000");
    // The USER mode advance of R0 and R1 happened at the release too.
    c.press_keys("RCL 0 RCL 1").unwrap();
    assert_eq!((c.y().to_f64(), c.x().to_f64()), (1.0, 2.0));
}

/// Check 86: after about 3 seconds the display shows `null`.
#[test]
fn user_sto_timeout_shows_null_and_the_release_does_nothing() {
    let mut c = matrix_a_2x3();
    c.press_keys("f RCL 7 STO").unwrap();
    c.hold(Key::Sqrt);
    c.hold_timeout();
    assert_eq!(c.display().text, "null");
    c.hold_timeout();
    assert_eq!(c.display().text, "null");
    c.release();
    assert_eq!(c.display().text, "7.0000");
    assert_eq!(c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 0.0);
    c.press_keys("RCL 0 RCL 1").unwrap();
    assert_eq!((c.y().to_f64(), c.x().to_f64()), (1.0, 1.0));
}

/// `null` ends the number being keyed in: the next digit starts a new one over it, and
/// `←` clears it whole.
#[test]
fn a_timeout_ends_the_number_being_keyed_in() {
    for keys in ["RCL", "STO", "STO +", "RCL +"] {
        let mut c = matrix_a_2x3();
        c.press_keys("8 ENTER 4 . 5 EEX 2").unwrap();
        c.press_keys(keys).unwrap();
        c.hold(Key::Sqrt);
        c.hold_timeout();
        c.release();
        assert_eq!(c.display().text, "450.0000", "{keys}");
        let mut cleared = c.clone();
        c.press_keys("3").unwrap();
        assert_eq!(c.display().text, "3", "{keys}");
        assert_eq!((c.y().to_f64(), c.z().to_f64()), (450.0, 8.0), "{keys}");
        cleared.press_keys("BSP").unwrap();
        assert_eq!(cleared.display().text, "0.0000", "{keys}");
    }
    // Without a number being keyed in, the stack lift stays off after ENTER.
    let mut c = matrix_a_2x3();
    c.press_keys("8 ENTER 4 ENTER RCL").unwrap();
    c.hold(Key::Sqrt);
    c.hold_timeout();
    c.release();
    c.press_keys("3").unwrap();
    assert_eq!((c.x().to_f64(), c.y().to_f64()), (3.0, 4.0));
}

/// The firmware lights no annunciator while it shows `null`, with USER, RAD, GRAD or
/// complex mode on (measured on the HP-15C ROM in a simulator). The annunciators come
/// back with the release.
#[test]
fn null_shows_no_annunciator() {
    for angle in ["g 8", "g 9"] {
        let mut c = matrix_a_2x3();
        c.press_keys(&format!("{angle} f TAN f RCL 7 STO")).unwrap();
        c.hold(Key::Sqrt);
        let held = c.display().annunciators;
        assert!(held.user && held.complex && (held.rad || held.grad));
        c.hold_timeout();
        let shown = c.display();
        assert_eq!(shown.text, "null");
        assert_eq!(shown.annunciators, hp15c_core::Annunciators::default());
        c.release();
        assert_eq!(c.display().annunciators, held);
    }
}

/// The other STO and RCL forms with a matrix letter wait like the one of check 86. R0 = 2 and
/// R1 = 3 name the element A(2,3), which holds 4; X is 9.
#[test]
fn every_element_form_waits_for_the_release() {
    // (keys before the letter, A(2,3) after the release, X after the release)
    let cases = [
        ("STO", 9.0, 9.0),
        ("STO +", 13.0, 9.0),
        ("STO -", -5.0, 9.0),
        ("RCL", 4.0, 4.0),
        ("RCL +", 4.0, 13.0),
        ("RCL -", 4.0, 5.0),
        ("f RCL STO", 9.0, 9.0),
        ("f RCL RCL", 4.0, 4.0),
        // x⇄, DSE and ISG of an element, and the row and column from Y and X.
        ("f 4", 9.0, 4.0),
        ("f 5", 3.0, 9.0),
        ("f 6", 5.0, 9.0),
        ("ENTER 2 ENTER 3 STO g", 9.0, 9.0),
        ("ENTER 2 ENTER 3 RCL g", 4.0, 4.0),
    ];
    for (keys, element, x) in cases {
        let mut c = matrix_a_2x3();
        c.press_keys("2 STO 0 3 STO 1 4 STO sqrt 9").unwrap();
        c.press_keys(keys).unwrap();
        let before = c.clone();
        c.hold(Key::Sqrt);
        assert_eq!(c.display().text, "A  2,3", "{keys}");
        // Nothing has happened yet.
        assert_eq!(
            c.stack(StackRegister::X),
            before.stack(StackRegister::X),
            "{keys}"
        );
        assert_eq!(
            c.matrix(MatrixName::A),
            before.matrix(MatrixName::A),
            "{keys}"
        );
        c.release();
        assert_eq!(
            c.matrix(MatrixName::A).get(2, 3).unwrap().to_f64(),
            element,
            "{keys}"
        );
        assert_eq!(c.x().to_f64(), x, "{keys}");
    }
}

/// `(i)` with a descriptor in I names an element too, and a timeout cancels it.
#[test]
fn an_element_named_through_i_waits_for_the_release() {
    for keys in ["STO", "RCL", "STO +", "f 4", "f 5"] {
        let mut c = matrix_a_2x3();
        c.press_keys("RCL CHS sqrt STO TAN 9").unwrap(); // I holds the descriptor of A
        c.press_keys(keys).unwrap();
        c.hold(Key::Cos);
        assert_eq!(c.display().text, "A  1,1", "{keys}");
        c.hold_timeout();
        assert_eq!(c.display().text, "null", "{keys}");
        c.release();
        assert_eq!(c.x().to_f64(), 9.0, "{keys}");
        assert_eq!(
            c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(),
            0.0,
            "{keys}"
        );
    }
}

/// The forms that do not name a matrix element act at once.
#[test]
fn other_store_and_recall_forms_act_at_hold() {
    let mut c = matrix_a_2x3();
    c.press_keys("9 STO").unwrap();
    c.hold(Key::D5); // R5
    assert_eq!(c.display().text, "9.0000");
    c.release();
    c.press_keys("g BSP RCL").unwrap();
    c.hold(Key::D5);
    assert_eq!(c.x().to_f64(), 9.0);
    c.release();
    // RCL MATRIX recalls the descriptor.
    c.press_keys("RCL CHS").unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.stack(StackRegister::X), Value::Matrix(MatrixName::A));
    c.release();
}

/// An element that cannot be resolved acts at once, so the error shows.
#[test]
fn an_unresolvable_element_acts_at_once() {
    // B is not dimensioned.
    let mut c = matrix_a_2x3();
    c.press_keys("5 STO").unwrap();
    c.hold(Key::Ex);
    assert_eq!(c.display().text, " Error  3");
    c.release();
    assert_eq!(c.display().text, " Error  3");

    // Row 5 is outside A.
    let mut c = matrix_a_2x3();
    c.press_keys("5 STO 0 RCL").unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, " Error  3");
    c.release();
    assert_eq!(c.display().text, " Error  3");
}

/// The firmware shows two-digit rows and columns like this; the radix mark is inferred.
#[test]
fn the_element_text_aligns_the_row_and_swaps_the_radix_mark() {
    let mut c = Calculator::new();
    c.press_keys("1 2 ENTER 3 f SIN sqrt 1 2 STO 0 3 STO 1 STO")
        .unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A 12,3");
    c.release();

    let mut c = Calculator::new();
    c.press_keys("3 ENTER 1 2 f SIN sqrt 1 STO 0 1 2 STO 1 STO")
        .unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A  1,12");
    c.release();

    let mut c = matrix_a_2x3();
    c.swap_digit_separators();
    c.press_keys("STO").unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A  1.1");
    c.release();
}

/// A result-matrix operation shows the result matrix's descriptor while held. C is the
/// result matrix and is not dimensioned yet.
#[test]
fn a_result_matrix_operation_waits_for_the_release() {
    let mut c = a_and_b_in_the_stack();
    c.hold(Key::Add);
    assert_eq!(c.display().text, "C     0  0");
    assert_eq!(c.stack(StackRegister::X), Value::Matrix(MatrixName::B));
    assert_eq!(c.matrix(MatrixName::C).rows(), 0);
    c.release();
    assert_eq!(c.display().text, "C     2  2");
    assert_eq!(c.matrix(MatrixName::C).get(2, 2).unwrap().to_f64(), 5.0);
}

#[test]
fn a_result_matrix_operation_timeout_cancels_it() {
    let mut c = a_and_b_in_the_stack();
    c.hold(Key::Multiply);
    c.hold_timeout();
    assert_eq!(c.display().text, "null");
    c.release();
    assert_eq!(c.stack(StackRegister::X), Value::Matrix(MatrixName::B));
    assert_eq!(c.matrix(MatrixName::C).rows(), 0);
}

/// An operation on matrices whose sizes do not fit, or a division by zero, shows its error
/// at once and has nothing to cancel. The firmware does this.
#[test]
fn a_result_matrix_operation_that_fails_shows_the_error_at_once() {
    for (keys, key, error) in [
        ("RCL CHS 10x", Key::Add, " Error 11"), // C has no elements yet
        ("0", Key::Divide, " Error  0"),
    ] {
        let mut c = a_and_b_in_the_stack();
        c.press_keys(keys).unwrap();
        c.hold(key);
        assert_eq!(c.display().text, error);
        c.hold_timeout();
        assert_eq!(c.display().text, error);
        c.release();
        assert_eq!(c.display().text, error);
    }
}

/// Not enough memory for the result matrix is an error that waits for the release.
#[test]
fn a_result_matrix_that_does_not_fit_fails_on_the_release() {
    let mut c = a_and_b_in_the_stack();
    c.press_keys("5 5 f SIN COS RCL CHS sqrt 2").unwrap(); // R0 to R55
    c.hold(Key::Multiply);
    assert_eq!(c.display().text, "C     0  0");
    c.release();
    assert_eq!(c.display().text, " Error 10");
}

/// A 0 on the diagonal of an LU form is found only at the release, unlike a division by the
/// number 0. The firmware does this.
#[test]
fn a_zero_on_the_diagonal_fails_on_the_release() {
    let mut c = Calculator::new();
    c.press_keys("2 ENTER f SIN sqrt f CHS 1 f RCL 4 STO sqrt 3 STO sqrt 2 STO sqrt 5 STO sqrt")
        .unwrap();
    c.press_keys("f RCL f EEX sqrt RCL CHS sqrt f CHS 9")
        .unwrap();
    c.press_keys("1 STO 0 STO 1 0 STO sqrt f EEX 10x RCL CHS sqrt")
        .unwrap();
    c.hold(Key::Reciprocal);
    assert_eq!(c.display().text, "C     0  0");
    c.release();
    assert_eq!(c.display().text, " Error  0");
}

/// Every operation that stores into the result matrix waits; the others act at once.
#[test]
fn only_operations_that_store_into_the_result_matrix_wait() {
    // 1/x with a descriptor in X (the inverse of B into C).
    let mut c = a_and_b_in_the_stack();
    c.hold(Key::Reciprocal);
    assert_eq!(c.display().text, "C     0  0");
    c.release();
    assert_eq!(c.display().text, "C     2  2");

    // MATRIX 9 (determinant, which leaves the LU form in the result matrix).
    let mut c = a_and_b_in_the_stack();
    c.press_keys("f CHS").unwrap();
    c.hold(Key::D9);
    assert_eq!(c.display().text, "C     0  0");
    c.release();
    assert_eq!(c.matrix(MatrixName::C).rows(), 2);

    // MATRIX 4 (transpose) works in place on X: at once.
    let mut c = a_and_b_in_the_stack();
    c.press_keys("f CHS").unwrap();
    c.hold(Key::D4);
    assert_eq!(c.display().text, "b     2  2");
    c.release();

    // A number-only operation acts at once.
    let mut c = Calculator::new();
    c.press_keys("2 ENTER 3").unwrap();
    c.hold(Key::Multiply);
    assert_eq!(c.display().text, "6.0000");
    c.release();
    // And so does 1/x of a number.
    c.hold(Key::Reciprocal);
    assert_eq!(c.display().text, "0.1667");
}

/// MEM and the other plain holds ignore the timeout.
#[test]
fn the_timeout_does_nothing_for_other_holds() {
    let mut c = Calculator::new();
    c.press_keys("g").unwrap();
    c.hold(Key::Rcl);
    let shown = c.display().text;
    c.hold_timeout();
    assert_eq!(c.display().text, shown);
    assert_ne!(shown, "null");
    c.release();
    assert_eq!(c.display().text, "0.0000");
}

#[test]
fn hold_while_held_releases_the_first_key() {
    let mut c = matrix_a_2x3();
    c.press_keys("7 STO").unwrap();
    c.hold(Key::Sqrt);
    // The second key goes down: the STO happens first.
    c.hold(Key::D5);
    assert_eq!(c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 7.0);
    assert_eq!(c.display().text, "5");
    c.release();
    assert_eq!(c.display().text, "5");
}

#[test]
fn press_while_held_releases_the_first_key() {
    let mut c = matrix_a_2x3();
    c.press_keys("7 STO").unwrap();
    c.hold(Key::Sqrt);
    c.press(Key::D5);
    assert!(!c.is_held());
    assert_eq!(c.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 7.0);
    assert_eq!(c.display().text, "5");

    // Held MEM is over when a key is pressed.
    let mut c = Calculator::new();
    c.press_keys("g").unwrap();
    c.hold(Key::Rcl);
    c.press(Key::D5);
    assert_eq!(c.display().text, "5");
}

/// An operation on an element that fails with the element's value shows its error at the
/// release.
#[test]
fn an_error_in_the_deferred_operation_shows_at_the_release() {
    let mut c = matrix_a_2x3();
    c.press_keys("0 STO /").unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A  1,1");
    c.release();
    assert_eq!(c.display().text, " Error  0");
}

/// A key that halts a running program does nothing more, and release has nothing to do.
#[test]
fn hold_stops_a_running_program() {
    let mut c = program_with_label_a();
    c.press_keys("5 f sqrt").unwrap(); // f A
    assert_eq!(c.run_state(), RunState::Running);
    c.hold(Key::Sst);
    assert_eq!(c.run_state(), RunState::Stopped);
    assert!(!c.is_held());
    c.release();
    assert_ne!(c.display().text, " running");
}

/// In program mode `hold` acts as `press` does.
#[test]
fn hold_in_program_mode_records_the_line() {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    c.hold(Key::D7);
    assert_eq!(c.display().text, "001-     7");
    c.release();
    assert_eq!(c.display().text, "001-     7");
    c.hold(Key::Sst);
    c.release();
}

/// Loading a program lets go of a held key without running what waited for it.
#[test]
fn load_program_lets_go_of_a_held_sst() {
    let mut c = Calculator::new();
    c.load_program("7\n8").unwrap();
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "001-     7");
    c.load_program("43 11\n43 32").unwrap();
    assert!(!c.is_held());
    assert_eq!(c.display().text, "0.0000");
    assert_eq!(c.current_line(), 0);
    c.release();
    assert_eq!(c.current_line(), 0);
    assert_eq!(c.display().text, "0.0000");
    assert_eq!(c.stack(StackRegister::X), Value::Number(0_u8.into()));
}

/// A load that fails changes nothing, and that includes the held key.
#[test]
fn a_failed_load_program_keeps_the_held_key() {
    let mut c = Calculator::new();
    c.load_program("7\n8").unwrap();
    c.hold(Key::Sst);
    assert!(c.load_program("43 11\n99").is_err());
    assert!(c.is_held());
    assert_eq!(c.display().text, "001-     7");
    // The release still runs line 1, the 7 of the old program.
    c.release();
    assert_eq!(c.stack(StackRegister::X), Value::Number(7_u8.into()));
}

/// The held display follows the radix mark at the time it is shown.
#[test]
fn swapping_the_marks_changes_a_held_element() {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER f SIN sqrt f CHS 1 5 STO").unwrap();
    c.hold(Key::Sqrt);
    assert_eq!(c.display().text, "A  1,1");
    c.swap_digit_separators();
    assert!(c.is_held());
    assert_eq!(c.display().text, "A  1.1");
    c.swap_digit_separators();
    assert_eq!(c.display().text, "A  1,1");
}

#[test]
fn swapping_the_marks_changes_a_held_program_line() {
    let mut c = Calculator::new();
    c.load_program("42 21 11").unwrap();
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "001-42,21,11");
    c.swap_digit_separators();
    assert_eq!(c.display().text, "001-42.21.11");
}

#[test]
fn swapping_the_marks_keeps_a_held_descriptor() {
    let mut c = a_and_b_in_the_stack();
    c.hold(Key::Add);
    assert_eq!(c.display().text, "C     0  0");
    c.swap_digit_separators();
    assert_eq!(c.display().text, "C     0  0");
}

#[test]
fn ending_an_overflowing_entry_by_swapping_the_marks_blinks() {
    let mut c = Calculator::new();
    c.press_keys("9 9 EEX 9 9").unwrap();
    assert!(!c.display().blinking);
    c.swap_digit_separators();
    assert!(c.display().blinking);
}

/// In program mode a held MEM shows only until the release; a pressed one stays.
#[test]
fn held_mem_in_program_mode_ends_at_the_release() {
    let mut c = Calculator::new();
    c.press_keys("g R/S g").unwrap();
    c.hold(Key::Rcl);
    assert_eq!(c.display().text, "19 46  0-0");
    c.release();
    assert_eq!(c.display().text, "000-");

    let mut p = Calculator::new();
    p.press_keys("g R/S g RCL").unwrap();
    assert_eq!(p.display().text, "19 46  0-0");
}

#[cfg(feature = "serde")]
#[test]
fn a_loaded_calculator_has_nothing_held() {
    let mut c = matrix_a_2x3();
    c.press_keys("7 STO").unwrap();
    c.hold(Key::Sqrt);
    assert!(c.is_held());
    let json = serde_json::to_string(&c).unwrap();
    assert!(!json.contains("held"));
    let mut back: Calculator = serde_json::from_str(&json).unwrap();
    assert!(!back.is_held());
    assert_eq!(back.display().text, "7");
    back.release();
    // The store did not happen in the copy.
    assert_eq!(back.matrix(MatrixName::A).get(1, 1).unwrap().to_f64(), 0.0);

    // The pressed mantissa display is saved, as MEM's is.
    let mut c = Calculator::new();
    c.press_keys("1 2 3 f BSP").unwrap();
    let back: Calculator = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(back.display().text, "1230000000");
    assert_eq!(back, c);
}

/// Check 87: in Run mode a held BST shows the line it moved back to; the release shows X
/// again and runs nothing. A pressed BST keeps showing X (Handbook pp. 67 and 82).
#[test]
fn held_bst_shows_the_previous_line_until_the_release() {
    let mut c = Calculator::new();
    c.press_keys("g R/S 1 2 3 g R/S 5 ENTER 6").unwrap();
    assert_eq!(c.current_line(), 3);
    c.press_keys("g").unwrap();
    c.hold(Key::Sst);
    assert_eq!(c.current_line(), 2);
    assert_eq!(c.display().text, "002-     2");
    c.release();
    assert_eq!(c.display().text, "6.0000");
    assert_eq!(c.current_line(), 2);
    // Pressed, it shows X at once.
    c.press_keys("g SST").unwrap();
    assert_eq!(c.current_line(), 1);
    assert_eq!(c.display().text, "6.0000");
}
