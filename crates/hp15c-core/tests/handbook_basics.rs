//! Foundation behavior (number entry, stack, registers, display formats) checked against the HP-15C Owner's Handbook.

mod common;

use common::{Numbers, assert_display, assert_stack, reg, run_table};
use hp15c_core::{AngleMode, Calculator, Error, Key, RadixMark, Real};

#[test]
fn chain_arithmetic() {
    run_table(&[
        ("2 ENTER 3 +", "5.0000"),
        ("9 ENTER 4 - 6 *", "30.0000"),
        ("5 ENTER 3 /", "1.6667"),
        ("4 ENTER 5 - ", "-1.0000"),
        ("1 2 ENTER 4 /", "3.0000"),
        // Handbook style chain: (3 + 4) x (5 - 2) with intermediate results on the stack.
        ("3 ENTER 4 + 5 ENTER 2 - *", "21.0000"),
        ("0 . 1 ENTER 0 . 2 +", "0.3000"),
        ("2 ENTER 3 / 3 *", "2.0000"),
        ("2 ENTER 3 / CHS", "-0.6667"),
    ]);
}

#[test]
fn rounding_does_not_change_stored_value() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "2 ENTER 3 /", "0.6667");
    assert_eq!(calc.mantissa_digits(), "6666666667");
    assert_display(&mut calc, "3 *", "2.0000");
    assert_eq!(calc.mantissa_digits(), "2000000000");
    // Changing the display format shows more of the same stored digits.
    assert_display(&mut calc, "2 ENTER 3 / f 7 9", "0.666666667");
}

#[test]
fn stack_lift_after_enter_clx_and_operations() {
    // ENTER disables lift: the next number overwrites the copy of X in X, Y keeps the first.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 6").unwrap();
    assert_stack(&calc, [6.0, 5.0, 0.0, 0.0]);

    // Four numbers fill the stack; a fifth pushes T out.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4").unwrap();
    assert_stack(&calc, [4.0, 3.0, 2.0, 1.0]);
    calc.press_keys("ENTER 5").unwrap();
    assert_stack(&calc, [5.0, 4.0, 3.0, 2.0]);

    // CLx disables lift: the next number replaces the cleared X.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 g BSP").unwrap();
    assert_stack(&calc, [0.0, 1.0, 0.0, 0.0]);
    calc.press_keys("3").unwrap();
    assert_stack(&calc, [3.0, 1.0, 0.0, 0.0]);

    // A completed operation enables lift: the next number is lifted over the result.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 3 + 4").unwrap();
    assert_stack(&calc, [4.0, 5.0, 0.0, 0.0]);

    // Operations drop the stack and T is copied into Z.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4 +").unwrap();
    assert_stack(&calc, [7.0, 2.0, 1.0, 1.0]);
}

#[test]
fn chs_on_a_zero_keeps_lift_state() {
    // From the original firmware. (keys, X and Y after them, with 8 in Y and 4 in X first)
    for (keys, x, y) in [
        ("g BSP CHS 3", 3.0, 8.0),
        ("sqrt BSP CHS CHS 3", 3.0, 8.0),
        ("g BSP f 7 2 CHS 3", 3.0, 8.0),
        ("g BSP CHS RCL 0", 0.0, 8.0),
        ("g BSP ENTER CHS 3", 3.0, 0.0),
        // Something else in between turns the lift on.
        ("g BSP STO 5 CHS 3", 3.0, 0.0),
        // A nonzero X turns it on.
        ("ENTER CHS 3", 3.0, -4.0),
    ] {
        let mut c = Calculator::new();
        c.press_keys("8 ENTER 4").unwrap();
        c.press_keys(keys).unwrap();
        assert_eq!((c.x().to_f64(), c.y().to_f64()), (x, y), "{keys}");
    }
}

#[test]
fn neutral_operations_keep_lift_state() {
    // After ENTER (lift off), STO enables lift and FIX then leaves it on.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER STO 1 f 7 2 7").unwrap();
    assert_stack(&calc, [7.0, 2.0, 2.0, 0.0]);

    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER CHS 7").unwrap();
    assert_stack(&calc, [7.0, -2.0, 2.0, 0.0]);

    // After a number is keyed in (lift on), STO keeps it on.
    let mut calc = Calculator::new();
    calc.press_keys("2 STO 1 7").unwrap();
    assert_stack(&calc, [7.0, 2.0, 0.0, 0.0]);

    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER g 7 g 8 g 9 7").unwrap();
    assert_stack(&calc, [7.0, 2.0, 0.0, 0.0]);
}

#[test]
fn last_x() {
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 3 +").unwrap();
    assert_eq!(calc.last_x().to_f64(), 3.0);
    // LSTx recalls with lift.
    calc.press_keys("g ENTER").unwrap();
    assert_stack(&calc, [3.0, 5.0, 0.0, 0.0]);

    // Classic use: 4 ENTER 5 x then LSTx to reuse 5.
    let mut calc = Calculator::new();
    calc.press_keys("4 ENTER 5 * g ENTER +").unwrap();
    assert_eq!(calc.x().to_f64(), 25.0);

    // CLx does not touch LASTx.
    let mut calc = Calculator::new();
    calc.press_keys("6 ENTER 2 / g BSP").unwrap();
    assert_eq!(calc.last_x().to_f64(), 2.0);
}

#[test]
fn roll_and_exchange_check_all_registers() {
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4").unwrap();
    assert_stack(&calc, [4.0, 3.0, 2.0, 1.0]);

    calc.press_keys("RDN").unwrap();
    assert_stack(&calc, [3.0, 2.0, 1.0, 4.0]);
    calc.press_keys("RDN").unwrap();
    assert_stack(&calc, [2.0, 1.0, 4.0, 3.0]);
    // Four R-down presses restore the stack.
    calc.press_keys("RDN RDN").unwrap();
    assert_stack(&calc, [4.0, 3.0, 2.0, 1.0]);

    calc.press_keys("g RDN").unwrap();
    assert_stack(&calc, [1.0, 4.0, 3.0, 2.0]);
    calc.press_keys("g RDN").unwrap();
    assert_stack(&calc, [2.0, 1.0, 4.0, 3.0]);

    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4 x<>y").unwrap();
    assert_stack(&calc, [3.0, 4.0, 2.0, 1.0]);
    calc.press_keys("x<>y").unwrap();
    assert_stack(&calc, [4.0, 3.0, 2.0, 1.0]);

    // x<>y and R-down enable stack lift.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 x<>y 5").unwrap();
    assert_stack(&calc, [5.0, 1.0, 2.0, 0.0]);
}

#[test]
fn sto_and_rcl() {
    let mut calc = Calculator::new();
    calc.press_keys("7 STO 0 8 STO 9 9 STO . 3").unwrap();
    assert_eq!(reg(&calc, 0, false), 7.0);
    assert_eq!(reg(&calc, 9, false), 8.0);
    assert_eq!(reg(&calc, 3, true), 9.0);
    assert_eq!(reg(&calc, 3, false), 0.0);
    calc.press_keys("g BSP RCL 0").unwrap();
    assert_eq!(calc.x().to_f64(), 7.0);
    calc.press_keys("RCL . 3").unwrap();
    // RCL lifts the stack and does not touch LASTx.
    assert_stack(&calc, [9.0, 7.0, 8.0, 7.0]);
    assert_eq!(calc.last_x().to_f64(), 0.0);
}

#[test]
fn sto_arithmetic() {
    let mut calc = Calculator::new();
    calc.press_keys("1 0 STO 2 3 STO + 2").unwrap();
    assert_eq!(reg(&calc, 2, false), 13.0);
    calc.press_keys("4 STO - 2").unwrap();
    assert_eq!(reg(&calc, 2, false), 9.0);
    calc.press_keys("2 STO * 2").unwrap();
    assert_eq!(reg(&calc, 2, false), 18.0);
    calc.press_keys("4 STO / 2").unwrap();
    assert_eq!(reg(&calc, 2, false), 4.5);
    // X is unchanged by STO arithmetic.
    assert_eq!(calc.x().to_f64(), 4.0);
    calc.press_keys("5 STO + . 1").unwrap();
    assert_eq!(reg(&calc, 1, true), 5.0);
}

#[test]
fn rcl_arithmetic() {
    let mut calc = Calculator::new();
    calc.press_keys("6 STO 4 2 RCL * 4").unwrap();
    assert_eq!(calc.x().to_f64(), 12.0);
    // RCL arithmetic leaves LASTx alone (hardware check 107): it is still the initial 0.
    assert_eq!(calc.last_x().to_f64(), 0.0);
    calc.press_keys("RCL + 4").unwrap();
    assert_eq!(calc.x().to_f64(), 18.0);
    calc.press_keys("RCL - 4").unwrap();
    assert_eq!(calc.x().to_f64(), 12.0);
    calc.press_keys("RCL / 4").unwrap();
    assert_eq!(calc.x().to_f64(), 2.0);
    // The stack does not lift or drop for RCL arithmetic.
    assert_eq!(calc.y().to_f64(), 6.0);
}

/// Hardware check 107, in FIX 4: `RCL ×` does not touch LASTx.
#[test]
fn rcl_arithmetic_leaves_last_x_alone() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "9 ENTER 1 +", "10.0000");
    assert_display(&mut calc, "6 STO 4 2 RCL * 4", "12.0000");
    assert_display(&mut calc, "g ENTER", "1.0000");
    assert_eq!(calc.last_x().to_f64(), 1.0);
}

#[test]
fn backspace_cancels_a_pending_sto_and_f_gives_the_gold_key() {
    // The ← cancels the STO and clears X, even with a number being keyed in, and the 1 is
    // a fresh digit. From the original firmware.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 6 7 STO BSP").unwrap();
    assert_stack(&calc, [0.0, 5.0, 0.0, 0.0]);
    calc.press_keys("1").unwrap();
    assert_eq!(reg(&calc, 1, false), 0.0);
    assert_stack(&calc, [1.0, 5.0, 0.0, 0.0]);
    // In program mode it deletes the line, as ← does.
    let mut calc = Calculator::new();
    calc.press_keys("g R/S 1 2 3 GTO BSP").unwrap();
    assert_eq!(calc.display().text, "002-     2");
    // (`STO SIN` cancels the STO the same way, and SIN is then a fresh key.) After the f
    // inside the STO the key is handled as if it followed that f (hardware checks 41, 65
    // and 71): `f 1` is →R.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER STO f 1").unwrap();
    assert_eq!(reg(&calc, 1, false), 0.0);
    assert_stack(&calc, [4.98097349, 0.4357787137, 0.0, 0.0]);
    assert!(!calc.display().annunciators.f);
    // f CLEAR PREFIX cancels a pending prefix.
    let mut calc = Calculator::new();
    calc.press_keys("f f BSP 7").unwrap();
    assert!(!calc.display().annunciators.f);
    assert_eq!(calc.x().to_f64(), 7.0);
    // ON cancels a pending STO.
    let mut calc = Calculator::new();
    calc.press_keys("5 STO ON 1").unwrap();
    assert_eq!(reg(&calc, 1, false), 0.0);
}

#[test]
fn clear_registers() {
    let mut calc = Calculator::new();
    calc.press_keys("5 STO 1 6 STO . 2 f x<>y").unwrap();
    assert_eq!(reg(&calc, 1, false), 0.0);
    assert_eq!(reg(&calc, 2, true), 0.0);
    // The stack is untouched.
    assert_eq!(calc.x().to_f64(), 6.0);
}

#[test]
fn fix_sci_eng() {
    run_table(&[
        ("f 7 2 1 2 3 4 5 ENTER", "12,345.00"),
        ("f 7 0 2 5 EEX 1 CHS ENTER", "3."),
        ("f 7 0 2 CHS 5 EEX 1 CHS ENTER", "-3."),
        ("f 7 9 1 ENTER 3 /", "0.333333333"),
        ("1 2 3 4 5 ENTER", "12,345.0000"),
        ("1 2 3 4 5 6 ENTER f 8 4", "1.2346   05"),
        ("1 2 3 4 5 6 CHS ENTER f 8 4", "-1.2346   05"),
        ("1 2 3 4 5 6 EEX 1 5 CHS ENTER f 8 4", "1.2346  -10"),
        ("2 ENTER 3 / f 8 4", "6.6667  -01"),
        ("f 8 4 0 ENTER", "0.0000   00"),
        ("f 8 0 5 ENTER", "5.       00"),
        // SCI 9 rounds to 10 digits but only 6 decimals fit beside the exponent.
        ("f 8 9 2 ENTER 3 /", "6.666666-01"),
        ("f 9 2 1 2 3 4 5 ENTER", "12.3     03"),
        ("f 9 2 1 2 3 4 5 EEX 4 CHS ENTER", "1.23     00"),
        ("f 9 2 1 2 3 4 5 EEX 9 CHS ENTER", "12.3    -06"),
        ("f 9 2 0 ENTER", "0.00     00"),
        ("f 9 4 1 EEX 5 ENTER", "100.00   03"),
    ]);
}

#[test]
fn fix_switches_to_sci_when_out_of_range() {
    run_table(&[
        // Too small: would round to all zeros.
        ("1 EEX 5 CHS ENTER", "1.0000  -05"),
        ("4 . 9 EEX 5 CHS ENTER", "4.9000  -05"),
        // Smallest value that still shows in FIX 4.
        ("5 EEX 5 CHS ENTER", "0.0001"),
        // More than 10 integer digits.
        ("1 EEX 1 0 ENTER", "1.0000   10"),
        ("1 0 0 0 0 0 0 0 0 0 ENTER", "1,000,000,000."),
        ("9 9 9 9 9 9 9 9 9 9 ENTER", "9,999,999,999."),
        ("1 EEX 9 9 ENTER", "1.0000   99"),
        ("f 7 2 1 EEX 4 CHS ENTER", "1.00    -04"),
    ]);
}

#[test]
fn fix_reduces_decimals_for_long_integer_parts() {
    run_table(&[
        ("1 2 3 4 5 6 7 8 9 ENTER", "123,456,789.0"),
        ("1 2 3 4 5 6 7 8 ENTER", "12,345,678.00"),
        ("1 2 3 4 5 6 7 ENTER", "1,234,567.000"),
        ("1 2 3 4 5 6 7 8 9 0 ENTER", "1,234,567,890."),
    ]);
}

#[test]
fn comma_grouping() {
    run_table(&[
        ("1 2 3 4 . 5 6 7 8 ENTER", "1,234.5678"),
        ("1 2 3 ENTER", "123.0000"),
        ("1 2 3 4 ENTER", "1,234.0000"),
        ("1 2 3 4 5 6 CHS ENTER", "-123,456.0000"),
        ("1 2 3 4 5 6 7 CHS ENTER", "-1,234,567.000"),
    ]);
}

/// Hardware checks 37, 38 and 67: the display shows a decimal point during entry only if
/// `.` was pressed, also after MEM or P/R ended the previous number and after EEX
/// (`12      00`). That commas group thousands during entry (`12,345`, check 67) is in
/// `digit_entry_display`.
#[test]
fn entry_shows_a_point_only_if_typed() {
    run_table(&[
        ("1 2 g RCL 3", "3"),
        ("1 2 g R/S g R/S 3", "3"),
        (". 0", "0.0"),
        ("1 2 3 . 4 5 6 7 EEX", "123.4567 00"),
        ("1 2 EEX", "12      00"),
    ]);
}

#[test]
fn digit_entry_display() {
    run_table(&[
        ("1 2 3 4 5", "12,345"),
        ("1 2 3 .", "123."),
        (".", "0."),
        (". 5", "0.5"),
        ("0", "0"),
        ("0 0 5", "005"),
        ("1 . 2 3 EEX 5", "1.23     05"),
        ("1 . 2 3 EEX 5 CHS", "1.23    -05"),
        ("1 . 2 3 EEX", "1.23     00"),
        ("EEX", "1       00"),
        ("EEX 3", "1       03"),
        ("1 EEX 1 2 3", "1       23"),
        ("1 2 CHS", "-12"),
        ("1 2 CHS CHS", "12"),
        ("1 2 3 BSP", "12"),
        ("1 . 5 BSP BSP", "1"),
        ("1 2 . BSP", "12"),
        ("1 EEX 5 BSP", "1       00"),
        ("1 EEX 5 BSP BSP", "1"),
        ("1 2 3 4 5 6 7 8 9 0", "1,234,567,890"),
        ("1 2 3 4 5 6 7 8 9 0 1 2", "1,234,567,890"),
        ("1 2 . 3 . 4", "12.34"),
        ("1 EEX . 5", "1       05"),
        ("1 EEX 5 EEX 6", "1       56"),
        ("1 2 EEX 3 CHS ENTER", "0.0120"),
    ]);
}

#[test]
fn backspace_when_not_entering_clears_x() {
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 5 ENTER BSP").unwrap();
    assert_stack(&calc, [0.0, 5.0, 1.0, 0.0]);
    // Like CLx, it disables lift.
    calc.press_keys("9").unwrap();
    assert_stack(&calc, [9.0, 5.0, 1.0, 0.0]);

    // Deleting every typed digit leaves X at zero with lift disabled.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 5 BSP").unwrap();
    assert_eq!(calc.display().text, "0.0000");
    calc.press_keys("7").unwrap();
    assert_stack(&calc, [7.0, 1.0, 0.0, 0.0]);
}

#[test]
fn entry_is_terminated_by_operations() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 2 3 ENTER", "123.0000");
    assert_display(&mut calc, "4 5", "45");
    assert_display(&mut calc, "+", "168.0000");
    assert_display(&mut calc, "1 . 5 CHS", "-1.5");
    // CHS outside entry negates X.
    assert_display(&mut calc, "+", "166.5000");
    assert_display(&mut calc, "CHS", "-166.5000");
}

#[test]
fn division_by_zero() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "5 ENTER 0 /", " Error  0");
    // The failed operation leaves the stack unchanged.
    assert_stack(&calc, [0.0, 5.0, 0.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 0.0);
    // The next key only clears the error.
    assert_display(&mut calc, "7", "0.0000");
    assert_stack(&calc, [0.0, 5.0, 0.0, 0.0]);
    assert_display(&mut calc, "7", "7");
    assert_display(&mut calc, "ENTER 0 /", " Error  0");
    assert_display(&mut calc, "ON", "0.0000");

    // The key that clears the error is not executed, so `f` does not become a prefix.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 ENTER 0 /", " Error  0");
    assert_display(&mut calc, "f", "0.0000");
    assert!(!calc.display().annunciators.f);
}

#[test]
fn failed_register_division_leaves_everything_unchanged() {
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 0 STO / 1").unwrap();
    assert_eq!(calc.display().text, " Error  0");
    calc.press_keys("ON").unwrap();
    assert_eq!(reg(&calc, 1, false), 0.0);
    // Dividing a register by X = 0 fails; RCL / with a zero register fails too.
    let mut calc = Calculator::new();
    calc.press_keys("5 RCL / 1").unwrap();
    assert_eq!(calc.display().text, " Error  0");
    calc.press_keys("ON").unwrap();
    assert_stack(&calc, [5.0, 0.0, 0.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 0.0);
}

#[test]
fn overflow_clamps_and_blinks() {
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER").unwrap();
    assert!(!calc.display().blinking);
    calc.press_keys("*").unwrap();
    let display = calc.display();
    assert!(display.blinking);
    assert_eq!(display.text, "9.999999 99");
    assert_eq!(calc.mantissa_digits(), "9999999999");
    assert_eq!(calc.x().exponent(), 99);
    assert_eq!(calc.x().mantissa(), 9_999_999_999);
    // Other keys execute and leave the flag set.
    calc.press_keys("1").unwrap();
    assert!(calc.display().blinking);
    assert_eq!(calc.display().text, "1");

    // `<-` clears flag 9 only: X and lift are unchanged.
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER *").unwrap();
    calc.press_keys("BSP").unwrap();
    assert!(!calc.display().blinking);
    assert_eq!(calc.mantissa_digits(), "9999999999");
    assert_eq!(calc.x().exponent(), 99);
    calc.press_keys("5").unwrap();
    assert_stack(&calc, [5.0, 9.999999999e99, 0.0, 0.0]);

    // ON clears it too.
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER * ON").unwrap();
    assert!(!calc.display().blinking);

    // A pending prefix makes `<-` CLEAR PREFIX instead.
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER * f BSP").unwrap();
    assert!(calc.display().blinking);

    // Typed overflow sets flag 9 when the entry ends.
    let mut calc = Calculator::new();
    calc.press_keys("9 9 9 EEX 9 9").unwrap();
    assert!(!calc.display().blinking);
    calc.press_keys("ENTER").unwrap();
    assert!(calc.display().blinking);
    assert_eq!(calc.mantissa_digits(), "9999999999");

    // Negative overflow, and overflow through STO arithmetic.
    let mut calc = Calculator::new();
    calc.press_keys("1 CHS EEX 9 9 ENTER 1 EEX 9 9 *").unwrap();
    assert!(calc.display().blinking);
    assert!(calc.x().is_negative());

    let mut calc = Calculator::new();
    calc.press_keys("9 EEX 9 9 STO 1 STO + 1").unwrap();
    assert!(calc.display().blinking);
    assert_eq!(
        reg(&calc, 1, false),
        Real::from_scaled(9_999_999_999, 90).to_f64()
    );
    calc.press_keys("ON").unwrap();
    assert!(!calc.display().blinking);
}

#[test]
fn underflow_gives_zero() {
    run_table(&[("1 EEX 9 9 CHS ENTER 1 EEX 1 CHS *", "0.0000")]);
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 CHS ENTER 1 EEX 1 CHS *")
        .unwrap();
    assert!(!calc.display().blinking);
}

#[test]
fn prefix_annunciators() {
    let mut calc = Calculator::new();
    calc.press_keys("f").unwrap();
    assert!(calc.display().annunciators.f);
    calc.press_keys("g").unwrap();
    let a = calc.display().annunciators;
    assert!(a.g && !a.f);
    calc.press_keys("f").unwrap();
    let a = calc.display().annunciators;
    assert!(a.f && !a.g);
    calc.press_keys("ON").unwrap();
    let a = calc.display().annunciators;
    assert!(!a.f && !a.g);
    // Executing a function clears the prefix.
    calc.press_keys("g ENTER").unwrap();
    assert!(!calc.display().annunciators.g);
    // STO g and RCL g light the g until the matrix is named, as in the original firmware.
    calc.press_keys("RCL g").unwrap();
    assert!(calc.display().annunciators.g);
    calc.press_keys("BSP").unwrap();
    assert!(!calc.display().annunciators.g);
}

#[test]
fn angle_mode_annunciators() {
    let mut calc = Calculator::new();
    assert_eq!(calc.angle_mode(), AngleMode::Deg);
    calc.press_keys("g 8").unwrap();
    assert_eq!(calc.angle_mode(), AngleMode::Rad);
    assert!(calc.display().annunciators.rad);
    calc.press_keys("g 9").unwrap();
    let a = calc.display().annunciators;
    assert!(a.grad && !a.rad);
    calc.press_keys("g 7").unwrap();
    let a = calc.display().annunciators;
    assert!(!a.grad && !a.rad);
}

#[test]
fn f_divide_and_f_multiply_wait_for_a_label() {
    // f with ÷ and × waits for a label (SOLVE and ∫, tested in
    // handbook_solve_and_integrate), so nothing happens yet and the f annunciator goes
    // off. (f with the A-E keys is GSB A to GSB E, tested in
    // handbook_registers_and_programming; f CHS and f EEX are MATRIX and RESULT, tested in
    // handbook_matrices.) A key that is no label cancels the SOLVE or ∫ and is then a fresh
    // key, after the f inside them too.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER f /").unwrap();
    assert!(!calc.display().annunciators.f);
    assert_stack(&calc, [5.0, 5.0, 0.0, 0.0]);
    // After the f inside the SOLVE the `*` is handled as if it followed that f: it
    // cancels the SOLVE and starts ∫, which waits for a label.
    calc.press_keys("f *").unwrap();
    assert!(!calc.display().annunciators.f);
    assert_eq!(
        calc.pending(),
        Some(hp15c_core::Pending::Integrate { dot: false })
    );
    assert_stack(&calc, [5.0, 5.0, 0.0, 0.0]);
}

#[test]
fn unknown_mnemonic_is_an_error_and_presses_nothing() {
    let mut calc = Calculator::new();
    assert!(calc.press_keys("1 2 FOO 3").is_err());
    assert_eq!(calc.display().text, "0.0000");
    calc.press(Key::D1);
    assert_eq!(calc.display().text, "1");
}

#[test]
fn error_type_is_exposed() {
    assert_eq!(Error::ImproperMath.number(), 0);
}

#[test]
fn index_register() {
    let mut calc = Calculator::new();
    calc.press_keys("7 STO TAN").unwrap();
    assert_eq!(calc.index_register().to_f64(), 7.0);
    calc.press_keys("3 STO + TAN").unwrap();
    assert_eq!(calc.index_register().to_f64(), 10.0);
    calc.press_keys("2 STO * f TAN").unwrap();
    assert_eq!(calc.index_register().to_f64(), 20.0);
    calc.press_keys("g BSP RCL TAN").unwrap();
    assert_eq!(calc.x().to_f64(), 20.0);
    calc.press_keys("4 RCL / f TAN").unwrap();
    assert_eq!(calc.x().to_f64(), 0.2);
    // f CLEAR REG clears I as well.
    calc.press_keys("f x<>y").unwrap();
    assert_eq!(calc.index_register().to_f64(), 0.0);
    // Direct registers are untouched by I.
    assert_eq!(reg(&calc, 0, false), 0.0);
}

#[test]
fn eng_negative_and_carry() {
    run_table(&[
        ("f 9 2 1 2 3 4 5 CHS ENTER", "-12.3     03"),
        ("f 9 2 1 2 3 4 5 CHS EEX 9 CHS ENTER", "-12.3    -06"),
        ("f 9 2 9 9 9 . 9 6 ENTER", "1.00     03"),
        ("f 9 2 9 9 9 . 9 6 CHS ENTER", "-1.00     03"),
    ]);
}

/// Hardware check 112: once EEX is pressed the display shows seven mantissa digits, cut,
/// and the number keeps all ten.
#[test]
fn exponent_entry_shows_seven_mantissa_digits() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 . 2 3 4 5 6 7 8 9 1", "1.234567891");
    assert_display(&mut calc, "EEX CHS 2", "1.234567-02");
    calc.press_keys("ENTER").unwrap();
    assert_eq!(calc.x().mantissa(), 1_234_567_891);
    assert_eq!(calc.x().exponent(), -2);
}

/// Owner's Handbook p. 61. The printed second line, `12.345.6700`, has a point where the
/// comma belongs: reversing the convention gives `12.345,6700`, and the third line shows
/// the power-up convention again. The chord ON and `.` is `swap_digit_separators`; it
/// ends the number being keyed in, so the display shows FIX 4 after it.
#[test]
fn digit_separators_example_on_page_61() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 2 3 4 5 . 6 7", "12,345.67");
    calc.swap_digit_separators();
    assert_eq!(calc.display().text, "12.345,6700");
    calc.swap_digit_separators();
    assert_eq!(calc.display().text, "12,345.6700");
    assert_eq!(calc.radix_mark(), RadixMark::Point);
}

#[test]
fn digit_separators_in_every_display() {
    let mut calc = Calculator::new();
    calc.swap_digit_separators();
    assert_eq!(calc.radix_mark(), RadixMark::Comma);
    // Digit entry.
    assert_display(&mut calc, "1 2 3 4 5", "12.345");
    assert_display(&mut calc, "1 2 3 .", "12.345.123,");
    assert_display(&mut calc, "CHS", "-12.345.123,");
    calc.press_keys("ENTER g BSP").unwrap();
    assert_display(&mut calc, "1 . 2 3 EEX 5", "1,23     05");
    assert_display(&mut calc, "CHS", "1,23    -05");
    // FIX, with and without grouping and a sign.
    assert_display(&mut calc, "g BSP", "0,0000");
    assert_display(&mut calc, "1 2 3 4 5 6 7 . 8 9 CHS ENTER", "-1.234.567,890");
    assert_display(&mut calc, "f 7 2", "-1.234.567,89");
    assert_display(&mut calc, "f 7 0", "-1.234.568,");
    // SCI and ENG, with exponents.
    assert_display(&mut calc, "f 8 3", "-1,235    06");
    assert_display(&mut calc, "f 9 2", "-1,23     06");
    assert_display(&mut calc, "1 2 3 4 5 EEX 7 CHS ENTER", "1,23    -03");
    assert_display(&mut calc, "f 8 4", "1,2345  -03");
    // The ten mantissa digits shown by f CLEAR PREFIX have no separator in either convention.
    assert_eq!(calc.mantissa_digits(), "1234500000");
}

#[test]
fn digit_separators_in_imaginary_display() {
    let mut calc = Calculator::new();
    // Real X is 12345 and imaginary X is 6789.5.
    calc.press_keys("1 2 3 4 5 ENTER 6 7 8 9 . 5 f TAN")
        .unwrap();
    assert_eq!(calc.display().text, "12,345.0000");
    calc.swap_digit_separators();
    assert_eq!(calc.display().text, "12.345,0000");
    calc.press_keys("f COS").unwrap();
    assert_eq!(calc.display().text, "6.789,5000");
    calc.swap_digit_separators();
    assert_eq!(calc.display().text, "6,789.5000");
}

/// Swapping ends a number being keyed in, without lifting the stack, and changes nothing
/// else: two swaps with no entry in progress leave the whole state as it was.
#[test]
fn swapping_keeps_the_rest_of_the_state() {
    let mut calc = Calculator::new();
    calc.press_keys("1 2 3 ENTER 4 5 6").unwrap();
    calc.swap_digit_separators();
    assert_eq!(calc.x(), Real::from(456_u16));
    assert_eq!(calc.y(), Real::from(123_u8));
    calc.press_keys("ENTER").unwrap();
    let before = calc.clone();
    calc.swap_digit_separators();
    calc.swap_digit_separators();
    assert_eq!(calc, before);
    assert_eq!(calc.radix_mark(), RadixMark::Comma);
}

/// A typed number that overflows ends as ENTER would end it: clamped, with flag 9 set.
#[test]
fn swapping_ends_an_overflowing_entry() {
    let mut calc = Calculator::new();
    calc.press_keys("9 9 EEX 9 9").unwrap();
    calc.swap_digit_separators();
    assert_eq!(calc.display().text, "9,999999 99");
    assert!(calc.display().blinking);
}

/// A display without separators keeps its text when they are swapped: program lines with
/// one or two keycodes, MEM, matrix descriptors and `Error n`. Program files do too.
#[test]
fn digit_separators_leave_other_displays_and_files_alone() {
    let mut calc = Calculator::new();
    calc.press_keys("g R/S 4 2 . 5 f 1").unwrap();
    let mut plain = calc.clone();
    calc.swap_digit_separators();
    assert_eq!(calc.radix_mark(), RadixMark::Comma);
    assert_eq!(calc.save_program(), plain.save_program());
    for keys in ["", "g SST", "g SST", "SST", "SST"] {
        calc.press_keys(keys).unwrap();
        plain.press_keys(keys).unwrap();
        assert_eq!(calc.display(), plain.display(), "after `{keys}`");
    }
    calc.press_keys("g R/S").unwrap();
    plain.press_keys("g R/S").unwrap();
    for keys in ["g RCL", "0 /"] {
        calc.press_keys(keys).unwrap();
        plain.press_keys(keys).unwrap();
        assert_eq!(calc.display(), plain.display(), "after `{keys}`");
    }
    assert_eq!(calc.display().text, " Error  0");
    // The matrix descriptor has no separators to flip.
    calc.press_keys("ENTER").unwrap();
    assert_display(&mut calc, "2 ENTER 3 f SIN sqrt RCL CHS sqrt", "A     2  3");
}

/// Hardware checks 9 and 9b: f CLEAR PREFIX ends the number being keyed in and leaves
/// stack lift enabled, so the next digit starts a new number above the 12.
#[test]
fn clear_prefix_ends_digit_entry() {
    let mut calc = Calculator::new();
    calc.press_keys("1 2 f BSP").unwrap();
    assert_eq!(calc.mantissa_digits(), "1200000000");
    assert_display(&mut calc, "3", "3");
    assert_display(&mut calc, "+", "15.0000");
    // Without the key the digits go on: 123.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 2 3", "123");
    // It cancels a pending prefix and still ends the entry.
    let mut calc = Calculator::new();
    calc.press_keys("1 2 f f BSP 3 +").unwrap();
    assert_display(&mut calc, "", "15.0000");
    // In P/R mode it does nothing.
    let mut calc = Calculator::new();
    calc.press_keys("g R/S f BSP").unwrap();
    assert_eq!(calc.program_lines().len(), 0);
}
