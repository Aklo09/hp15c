//! Register, flag and loop-counter operations checked against the HP-15C Owner's
//! Handbook. Page numbers are the printed ones.

mod common;

use common::{assert_display, assert_stack, reg};
use hp15c_core::{Calculator, Error};

/// The value of data register `n` in indirect numbering.
#[track_caller]
fn num(calc: &Calculator, n: u8) -> f64 {
    calc.register_by_number(n)
        .expect("register exists")
        .to_f64()
}

/// Presses `keys` and asserts that an error was shown, then clears it.
#[track_caller]
fn assert_error(calc: &mut Calculator, keys: &str, error: u8) {
    assert_display(calc, keys, &format!("Error {error}"));
    // The next key only clears the error.
    calc.press_keys("ENTER").unwrap();
}

/// Like [`assert_error`] for keys that enter no digits, and checks that the stack is
/// unchanged.
#[track_caller]
fn assert_op_error(calc: &mut Calculator, keys: &str, error: u8) {
    let stack = [calc.x(), calc.y(), calc.z(), calc.t()];
    assert_display(calc, keys, &format!("Error {error}"));
    assert_eq!(
        [calc.x(), calc.y(), calc.z(), calc.t()],
        stack,
        "after `{keys}`"
    );
    calc.press_keys("ENTER").unwrap();
}

/// DIM (i) and RCL DIM (i), pp. 76-77 and p. 216.
#[test]
fn dim_examples() {
    let mut c = Calculator::new();
    assert_eq!(c.highest_register(), 19);
    assert_display(&mut c, "6 0 f SIN COS", "60.0000");
    assert_eq!(c.highest_register(), 60);
    assert_display(&mut c, "1 f SIN COS", "1.0000");
    assert_eq!(c.highest_register(), 1);
    // R1 and R0 are allocated; R2 is not.
    assert_display(&mut c, "5 STO 1", "5.0000");
    assert_op_error(&mut c, "STO 2", 3);
    assert_display(&mut c, "1 9 f SIN COS", "19.0000");
    assert_display(&mut c, "RCL SIN COS", "19.0000");
    assert_stack(&c, [19.0, 19.0, 5.0, 1.0]);
    assert_eq!(c.highest_register(), 19);
    // A value of less than 1 allocates R1 (p. 216); above 65 is Error 10.
    assert_display(&mut c, "0 f SIN COS", "0.0000");
    assert_eq!(c.highest_register(), 1);
    assert_display(&mut c, "6 5 f SIN COS", "65.0000");
    assert_eq!(c.highest_register(), 65);
    assert_error(&mut c, "6 6 f SIN COS", 10);
    assert_eq!(c.highest_register(), 65);
    assert_error(&mut c, "1 EEX 1 0 f SIN COS", 10);
    // Only the integer part counts, and a negative value gives 1.
    assert_display(&mut c, "3 0 . 9 f SIN COS", "30.9000");
    assert_eq!(c.highest_register(), 30);
    assert_display(&mut c, "5 CHS f SIN COS", "-5.0000");
    assert_eq!(c.highest_register(), 1);
}

/// DIM (i) reads X, not I, and keeps the stack and LASTx.
#[test]
fn dim_uses_x_and_keeps_stack() {
    let mut c = Calculator::new();
    c.press_keys("4 0 STO TAN 7 ENTER 2 5").unwrap();
    c.press_keys("f SIN COS").unwrap();
    assert_eq!(c.highest_register(), 25);
    assert_stack(&c, [25.0, 7.0, 40.0, 0.0]);
    assert_eq!(c.index_register().to_f64(), 40.0);
}

/// Shrinking discards registers and growing adds zeros (p. 217).
#[test]
fn dim_shrink_and_grow() {
    let mut c = Calculator::new();
    c.press_keys("3 0 f SIN COS 9 STO TAN 8 STO COS").unwrap();
    c.press_keys("5 STO 5").unwrap();
    assert_eq!(c.highest_register(), 30);
    c.press_keys("1 0 f SIN COS").unwrap();
    assert_eq!(c.register_by_number(30), Err(Error::ImproperRegister));
    assert_eq!(c.register_by_number(11), Err(Error::ImproperRegister));
    assert_eq!(num(&c, 9), 8.0);
    c.press_keys("4 0 f SIN COS").unwrap();
    assert_eq!(num(&c, 30), 0.0);
    assert_eq!(num(&c, 9), 8.0);
    assert_eq!(reg(&c, 5, false), 5.0);
}

/// Direct registers above dd are Error 3 too (p. 217).
#[test]
fn direct_registers_follow_dim() {
    let mut c = Calculator::new();
    c.press_keys("1 0 f SIN COS").unwrap();
    assert_error(&mut c, "7 STO . 5", 3);
    assert_op_error(&mut c, "RCL . 5", 3);
    assert_op_error(&mut c, "f 4 . 5", 3);
    assert_op_error(&mut c, "STO + . 5", 3);
    assert_op_error(&mut c, "f 6 . 5", 3);
    assert!(c.register(hp15c_core::Reg::dotted(5).unwrap()).is_err());
    assert_display(&mut c, "7 STO . 0", "7.0000");
    assert_eq!(c.register_by_number(10).map(|r| r.to_f64()), Ok(7.0));
}

/// CLEAR REG zeroes R0 to Rdd and I but leaves dd (p. 76).
#[test]
fn clear_reg_keeps_dd() {
    let mut c = Calculator::new();
    c.press_keys("3 0 f SIN COS 5 STO TAN 2 0 STO TAN 9 STO COS")
        .unwrap();
    assert_eq!(num(&c, 20), 9.0);
    c.press_keys("f x<>y").unwrap();
    assert_eq!(c.highest_register(), 30);
    assert_eq!(num(&c, 20), 0.0);
    assert_eq!(c.index_register().to_f64(), 0.0);
}

/// Storing, recalling, exchanging and register arithmetic through I and (i), pp. 111-112.
#[test]
fn section_10_register_examples() {
    let mut c = Calculator::new();
    // Storing and recalling (p. 111).
    c.press_keys("f x<>y").unwrap();
    assert_display(&mut c, "1 2 . 3 4 5 6 STO TAN", "12.3456");
    assert_display(&mut c, "7 sqrt", "2.6458");
    assert_display(&mut c, "STO COS", "2.6458");
    assert_display(&mut c, "RCL TAN", "12.3456");
    assert_display(&mut c, "RCL COS", "2.6458");
    assert_display(&mut c, "f 4 . 2", "2.6458");
    // Exchanging the X-register (p. 112).
    assert_display(&mut c, "f 4 TAN", "12.3456");
    assert_display(&mut c, "RCL TAN", "2.6458");
    assert_display(&mut c, "f 4 COS", "0.0000");
    assert_display(&mut c, "RCL COS", "2.6458");
    assert_display(&mut c, "f 4 2", "2.6458");
    // Storage register arithmetic (p. 112).
    assert_display(&mut c, "1 0 STO + TAN", "10.0000");
    assert_display(&mut c, "RCL TAN", "12.6458");
    assert_display(&mut c, "g EEX STO / COS", "3.1416");
    assert_display(&mut c, "RCL COS", "0.8422");
    assert_display(&mut c, "f 4 . 2", "0.8422");
}

/// x⇄ leaves LASTx alone and swaps with I.
#[test]
fn exchange_keeps_last_x() {
    let mut c = Calculator::new();
    c.press_keys("2 ENTER 3 + 7 STO TAN 9 f 4 TAN").unwrap();
    assert_eq!(c.last_x().to_f64(), 3.0);
    assert_eq!(c.x().to_f64(), 7.0);
    assert_eq!(c.index_register().to_f64(), 9.0);
}

/// Indirect addressing reaches R20 to R65 and uses |integer part of I|.
#[test]
fn indirect_numbering() {
    let mut c = Calculator::new();
    c.press_keys("6 5 f SIN COS").unwrap();
    c.press_keys("6 5 . 9 CHS STO TAN 4 2 STO COS").unwrap();
    assert_eq!(num(&c, 65), 42.0);
    assert_eq!(c.register_by_number(66), Err(Error::ImproperRegister));
    c.press_keys("1 5 STO TAN 1 STO + COS RCL COS").unwrap();
    assert_stack(&c, [1.0, 1.0, 15.0, 42.0]);
    assert_eq!(reg(&c, 5, true), 1.0);
    // I = 0.9 addresses R0.
    c.press_keys("0 . 9 STO TAN 5 STO COS").unwrap();
    assert_eq!(reg(&c, 0, false), 5.0);
}

/// An (i) beyond dd or beyond 65 is Error 3.
#[test]
fn indirect_errors() {
    let mut c = Calculator::new();
    c.press_keys("2 0 STO TAN").unwrap();
    assert_op_error(&mut c, "RCL COS", 3);
    assert_op_error(&mut c, "STO COS", 3);
    assert_op_error(&mut c, "f 4 COS", 3);
    assert_op_error(&mut c, "RCL * COS", 3);
    assert_op_error(&mut c, "STO - COS", 3);
    assert_op_error(&mut c, "f 5 COS", 3);
    assert_op_error(&mut c, "f 6 COS", 3);
    c.press_keys("6 6 STO TAN 6 5 f SIN COS").unwrap();
    assert_op_error(&mut c, "RCL COS", 3);
    c.press_keys("1 EEX 1 0 STO TAN").unwrap();
    assert_op_error(&mut c, "RCL COS", 3);
    // A failed register arithmetic leaves the register alone.
    c.press_keys("1 9 f SIN COS 5 STO 3 2 0 STO TAN 2 ENTER")
        .unwrap();
    assert_error(&mut c, "STO / COS", 3);
    assert_eq!(reg(&c, 3, false), 5.0);
}

/// ISG and DSE loop sequences, p. 111.
#[test]
fn isg_and_dse_sequences() {
    let mut c = Calculator::new();
    c.press_keys("0 . 0 0 6 0 2 STO 2").unwrap();
    for expected in [2.00602, 4.00602, 6.00602, 8.00602] {
        c.press_keys("f 6 2").unwrap();
        assert_eq!(reg(&c, 2, false), expected);
    }
    c.press_keys("6 . 0 0 0 0 2 STO . 2").unwrap();
    for expected in [4.00002, 2.00002, 0.00002] {
        c.press_keys("f 5 . 2").unwrap();
        assert_eq!(reg(&c, 2, true), expected);
    }
    // The stack is untouched.
    assert_stack(&c, [6.00002, 0.00602, 0.0, 0.0]);
}

/// ISG and DSE through I and (i), and with a default step (p. 116).
#[test]
fn isg_and_dse_indirect() {
    let mut c = Calculator::new();
    // The control number in I itself; yy = 0 steps by 1.
    c.press_keys("3 . 0 1 STO TAN f 6 TAN").unwrap();
    assert_eq!(c.index_register().to_f64(), 4.01);
    // Through (i): I = 25 addresses R25.
    c.press_keys("3 0 f SIN COS 2 5 STO TAN 2 . 0 0 5 0 3 STO COS")
        .unwrap();
    c.press_keys("f 5 COS").unwrap();
    assert_eq!(num(&c, 25), -1.00503);
    assert_eq!(c.index_register().to_f64(), 25.0);
}

/// A counter that crosses zero moves the fraction to the new sign.
#[test]
fn isg_and_dse_cross_zero() {
    let mut c = Calculator::new();
    c.press_keys("1 . 0 0 5 0 1 CHS STO 1 f 6 1").unwrap();
    assert_eq!(reg(&c, 1, false), 0.00501);
    c.press_keys("f 5 1").unwrap();
    assert_eq!(reg(&c, 1, false), -1.00501);
    c.press_keys("f 5 1").unwrap();
    assert_eq!(reg(&c, 1, false), -2.00501);
    c.press_keys("f 6 1 f 6 1").unwrap();
    assert_eq!(reg(&c, 1, false), 0.00501);
}

/// Indirect flags, p. 109.
#[test]
fn indirect_flags() {
    let mut c = Calculator::new();
    c.press_keys("3 STO TAN").unwrap();
    c.press_keys("g 4 TAN").unwrap();
    assert!(!c.display().blinking);
    // Flag 9 through I is the overflow flag.
    c.press_keys("9 . 5 STO TAN g 4 TAN").unwrap();
    assert!(c.display().blinking);
    c.press_keys("9 CHS STO TAN g 5 TAN").unwrap();
    assert!(!c.display().blinking);
    // F? from the keyboard does nothing visible.
    assert_display(&mut c, "g 6 TAN", "-9.0000");
    // SF 9 and CF 9 directly.
    c.press_keys("g 4 9").unwrap();
    assert!(c.display().blinking);
    c.press_keys("g 5 9").unwrap();
    assert!(!c.display().blinking);
}

/// A flag number above 9 in I is Error 6.
#[test]
fn indirect_flag_errors() {
    let mut c = Calculator::new();
    c.press_keys("1 0 STO TAN").unwrap();
    assert_op_error(&mut c, "g 4 TAN", 6);
    assert_op_error(&mut c, "g 5 TAN", 6);
    assert_op_error(&mut c, "g 6 TAN", 6);
    c.press_keys("1 EEX 1 5 STO TAN").unwrap();
    assert_op_error(&mut c, "g 4 TAN", 6);
}

/// FIX I, SCI I and ENG I take n from I and clamp it to 0 to 9, p. 116.
#[test]
fn indirect_format_clamps() {
    // Sets I, then shows 1/3 in the format named by `format`.
    let show = |i: &str, format: &str| {
        let mut c = Calculator::new();
        c.press_keys(&format!("{i} STO TAN 1 ENTER 3 / {format} TAN"))
            .unwrap();
        c.display().text
    };
    assert_eq!(show("2 . 9", "f 7"), "0.33");
    assert_eq!(show("2 . 9", "f 8"), "3.33 -01");
    assert_eq!(show("2 . 9", "f 9"), "333. -03");
    assert_eq!(show("0", "f 7"), "3. -01");
    // Below zero acts as 0 (FIX 0) and above 9 acts as 9.
    assert_eq!(show("5 CHS", "f 7"), "3. -01");
    assert_eq!(show("0 . 5 CHS", "f 7"), "3. -01");
    assert_eq!(show("9", "f 7"), "0.333333333");
    assert_eq!(show("1 5", "f 7"), "0.333333333");
    assert_eq!(show("1 EEX 1 2", "f 7"), "0.333333333");
    assert_eq!(show("1 5", "f 8"), show("9", "f 8"));
    assert_eq!(show("5 CHS", "f 8"), show("0", "f 8"));
}

/// The statistics registers R2 to R7 need dd of at least 7 (p. 49): every statistics
/// operation is Error 3 and changes nothing.
#[test]
fn statistics_need_r7() {
    // S+, S-, x-bar, s, L.R., y-hat r and CLEAR SIGMA.
    for keys in ["S+", "g S+", "g 0", "g .", "f S+", "f .", "f GSB"] {
        let mut c = Calculator::new();
        c.press_keys("1 ENTER 2 S+ 3 ENTER 4 5 f SIN COS 6 f SIN COS")
            .unwrap();
        let stack = [c.x(), c.y(), c.z(), c.t()];
        let last_x = c.last_x();
        assert_display(&mut c, keys, "Error 3");
        assert_eq!([c.x(), c.y(), c.z(), c.t()], stack, "after `{keys}`");
        assert_eq!(c.last_x(), last_x, "after `{keys}`");
    }
    // With R7 allocated they work, and the sums survived the resize.
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 2 S+ 3 ENTER 4 5 f SIN COS 7 f SIN COS")
        .unwrap();
    assert_eq!(reg(&c, 2, false), 1.0);
    c.press_keys("5 ENTER 6 S+").unwrap();
    assert_eq!(reg(&c, 2, false), 2.0);
}

/// Presses each `(keys, expected display)` pair in order on `calc`.
#[track_caller]
fn assert_steps(calc: &mut Calculator, steps: &[(&str, &str)]) {
    for (keys, expected) in steps {
        assert_display(calc, keys, expected);
    }
}

/// Keys the can program of pp. 71-73 in P/R mode, checking each line.
#[track_caller]
fn load_can_program(c: &mut Calculator) {
    assert_steps(
        c,
        &[
            ("g R/S", "000-"),
            ("f RDN", "000-"),
            ("f SST sqrt", "001-42,21,11"),
            ("STO 0", "002-   44  0"),
            ("g sqrt", "003-   43 11"),
            ("g EEX", "004-   43 26"),
            ("*", "005-      20"),
            ("STO 4", "006-   44  4"),
            ("STO + 1", "007-44,40, 1"),
            ("R/S", "008-      31"),
            ("*", "009-      20"),
            ("f R/S", "010-   42 31"),
            ("STO + 2", "011-44,40, 2"),
            ("RCL 0", "012-   45  0"),
            ("/", "013-      10"),
            ("2", "014-       2"),
            ("*", "015-      20"),
            ("RCL 4", "016-   45  4"),
            ("2", "017-       2"),
            ("*", "018-      20"),
            ("+", "019-      40"),
            ("STO + 3", "020-44,40, 3"),
            ("g GSB", "021-   43 32"),
        ],
    );
}

/// Program A, the falling-object program, pp. 67-68. Nothing recorded changes X.
#[test]
fn program_a_is_recorded_line_by_line() {
    let mut c = Calculator::new();
    c.press_keys("7 ENTER 8").unwrap();
    assert!(!c.display().annunciators.prgm);
    assert_steps(
        &mut c,
        &[
            ("g R/S", "000-"),
            ("f RDN", "000-"),
            ("f SST sqrt", "001-42,21,11"),
            ("2", "002-       2"),
            ("*", "003-      20"),
            ("9", "004-       9"),
            (".", "005-      48"),
            ("8", "006-       8"),
            ("/", "007-      10"),
            ("sqrt", "008-      11"),
            ("g GSB", "009-   43 32"),
        ],
    );
    assert!(c.display().annunciators.prgm);
    assert_eq!(c.current_line(), 9);
    assert_eq!(c.program_lines().len(), 9);
    // Back in Run mode the stack is as it was, and the line position is kept.
    assert_display(&mut c, "g R/S", "8.0000");
    assert!(!c.display().annunciators.prgm);
    assert_stack(&c, [8.0, 7.0, 0.0, 0.0]);
    assert_eq!(c.current_line(), 9);
}

/// The Horner program, p. 80.
#[test]
fn horner_program_listing() {
    let mut c = Calculator::new();
    assert_steps(
        &mut c,
        &[
            ("g R/S", "000-"),
            ("f SST ex", "001-42,21,12"),
            ("5", "002-       5"),
            ("*", "003-      20"),
            ("2", "004-       2"),
            ("+", "005-      40"),
            ("*", "006-      20"),
            ("*", "007-      20"),
            ("*", "008-      20"),
            ("g GSB", "009-   43 32"),
        ],
    );
    c.press_keys("g R/S 7 ENTER ENTER ENTER").unwrap();
    assert_stack(&c, [7.0, 7.0, 7.0, 7.0]);
}

/// The editing walkthrough on the can program, pp. 83-85.
#[test]
fn can_program_editing() {
    let mut c = Calculator::new();
    load_can_program(&mut c);
    assert_eq!(c.program_lines().len(), 21);
    assert_steps(
        &mut c,
        &[
            // Go to line 020; this does not record the GTO.
            ("GTO CHS 0 2 0", "020-44,40, 3"),
            ("BSP", "019-      40"),
            ("g SST g SST g SST", "016-   45  4"),
            ("BSP", "015-      20"),
            ("RCL 2", "016-   45  2"),
            ("GTO CHS 0 1 1", "011-44,40, 2"),
            ("BSP", "010-   42 31"),
            ("g SST g SST", "008-      31"),
            ("BSP", "007-44,40, 1"),
            ("RCL 1", "008-   45  1"),
            ("g SST", "007-44,40, 1"),
            ("BSP", "006-   44  4"),
            ("BSP", "005-      20"),
            ("STO 2", "006-   44  2"),
        ],
    );
    assert_eq!(c.program_lines().len(), 18);
    // SST scrolls forward and wraps from the last line to 000.
    assert_steps(
        &mut c,
        &[("GTO CHS 0 1 8", "018-   43 32"), ("SST", "000-")],
    );
}

/// Stepping, deleting and going to a line at the edges of program memory, p. 82-87.
#[test]
fn program_navigation_edges() {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    // No lines: BST and SST stay at 000, and ← does nothing.
    assert_steps(
        &mut c,
        &[("g SST", "000-"), ("SST", "000-"), ("BSP", "000-")],
    );
    assert_error(&mut c, "GTO CHS 0 0 1", 4);
    c.press_keys("1 2 3").unwrap();
    assert_steps(
        &mut c,
        &[
            ("SST", "000-"),
            ("g SST", "003-       3"),
            ("GTO CHS 0 0 0", "000-"),
            ("BSP", "000-"),
            ("GTO CHS 0 0 3", "003-       3"),
        ],
    );
    assert_error(&mut c, "GTO CHS 0 0 4", 4);
    assert_eq!(c.program_lines().len(), 3);
    assert_display(&mut c, "f RDN", "000-");
    assert!(c.program_lines().is_empty());
}

/// Run mode: GTO CHS nnn, CLEAR PRGM and BST move the line but keep the program and X,
/// pp. 67 and 82.
#[test]
fn run_mode_line_moves() {
    let mut c = Calculator::new();
    c.press_keys("g R/S 1 2 3 g R/S 5 ENTER 6").unwrap();
    assert_eq!(c.current_line(), 3);
    assert_display(&mut c, "g SST", "6.0000");
    assert_eq!(c.current_line(), 2);
    assert_display(&mut c, "GTO CHS 0 0 1", "6.0000");
    assert_eq!(c.current_line(), 1);
    assert_stack(&c, [6.0, 5.0, 0.0, 0.0]);
    assert_display(&mut c, "f RDN", "6.0000");
    assert_eq!(c.current_line(), 0);
    assert_eq!(c.program_lines().len(), 3);
    // BST from line 000 wraps to the last line.
    c.press_keys("g SST").unwrap();
    assert_eq!(c.current_line(), 3);
    assert_error(&mut c, "GTO CHS 0 0 4", 4);
    assert_eq!(c.current_line(), 3);
    // The stack-lift flag is not touched: 6 ENTER leaves lift disabled, and BST keeps it.
    c.press_keys("ENTER g SST 7").unwrap();
    assert_stack(&c, [7.0, 6.0, 5.0, 0.0]);
}

/// In P/R mode nothing touches the stack, registers or flags, and ← deletes a line
/// instead of clearing the overflow flag (p. 83).
#[test]
fn program_mode_leaves_calculator_alone() {
    let mut c = Calculator::new();
    c.press_keys("1 EEX 9 9 ENTER *").unwrap();
    c.press_keys("3 STO 4 f 7 2 ENTER").unwrap();
    assert!(c.display().blinking);
    let stack = (c.x(), c.y(), c.z(), c.t(), c.last_x());
    let r4 = reg(&c, 4, false);
    c.press_keys("g R/S 9 STO 4 sqrt f 7 5 f SIN COS GTO CHS 0 0 0 f x<>y")
        .unwrap();
    assert_eq!(c.program_lines().len(), 6);
    assert_eq!(
        (c.x(), c.y(), c.z(), c.t(), c.last_x()),
        stack,
        "stack in P/R mode"
    );
    assert_eq!(reg(&c, 4, false), r4);
    assert!(c.display().blinking);
    // CLEAR REG was recorded, and ← deletes a line.
    c.press_keys("GTO CHS 0 0 6 BSP").unwrap();
    assert_eq!(c.program_lines().len(), 5);
    assert!(c.display().blinking);
    assert_eq!(c.highest_register(), 19);
    // In Run mode ← clears the overflow flag only.
    c.press_keys("g R/S BSP").unwrap();
    assert!(!c.display().blinking);
    assert_eq!(c.program_lines().len(), 5);
}

/// An error in P/R mode shows and clears like one in Run mode.
#[test]
fn program_mode_errors_clear_on_next_key() {
    let mut c = Calculator::new();
    c.press_keys("g R/S 5").unwrap();
    assert_display(&mut c, "GTO CHS 0 0 9", "Error 4");
    assert_display(&mut c, "7", "001-       5");
    assert_eq!(c.program_lines().len(), 1);
    assert_display(&mut c, "7", "002-       7");
}

/// MEM, pp. 76-77 and 216, and the pp-b numbers.
#[test]
fn mem_examples() {
    let mut c = Calculator::new();
    assert_display(&mut c, "g RCL", "19 46 0-0");
    // The next key runs normally and is not swallowed.
    assert_display(&mut c, "5", "5.");
    assert_display(&mut c, "ENTER 1 f SIN COS", "1.0000");
    assert_display(&mut c, "g RCL", "1 64 0-0");
    assert_display(&mut c, "1 9 f SIN COS", "19.0000");
    assert_display(&mut c, "RCL SIN COS", "19.0000");
    assert_display(&mut c, "g RCL", "19 46 0-0");
    let status = c.memory_status();
    assert_eq!(
        (
            status.highest_data_register,
            status.uncommitted_registers,
            status.program_registers,
            status.spare_bytes
        ),
        (19, 46, 0, 0)
    );
    // One line takes a register and leaves 6 bytes in it.
    c.press_keys("g R/S 1").unwrap();
    assert_display(&mut c, "g RCL", "19 45 1-6");
    // Seven bytes still fit in that register; the eighth takes another.
    c.press_keys("1 1 1 1 1 1").unwrap();
    assert_display(&mut c, "g RCL", "19 45 1-0");
    c.press_keys("1").unwrap();
    assert_display(&mut c, "g RCL", "19 44 2-6");
    // MEM works in P/R mode too; the program line shows again afterwards.
    c.press_keys("f SST 1").unwrap();
    assert_display(&mut c, "g RCL", "19 44 2-5");
}

/// Memory full is Error 4 and the program is unchanged, p. 87 and p. 216.
#[test]
fn program_memory_full() {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    for _ in 0..322 {
        c.press_keys("1").unwrap();
    }
    assert_eq!(c.program_lines().len(), 322);
    assert_eq!(c.memory_status().to_string(), "19 0 46-0");
    assert_display(&mut c, "1", "Error 4");
    assert_eq!(c.program_lines().len(), 322);
    assert_eq!(c.current_line(), 322);
    // Deleting a line makes room again.
    // The first key only clears the error.
    assert_display(&mut c, "BSP BSP", "321-       1");
    assert_display(&mut c, "1", "322-       1");
}

/// A two-byte line that does not fit is Error 4 even when one byte is free.
#[test]
fn two_byte_line_needs_two_bytes() {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    for _ in 0..321 {
        c.press_keys("1").unwrap();
    }
    assert_display(&mut c, "f 7 2", "Error 4");
    assert_eq!(c.program_lines().len(), 321);
    // The first key only clears the error.
    assert_display(&mut c, "1 1", "322-       1");
}

/// With dd = 1 the program can hold 448 bytes (p. 70).
#[test]
fn program_memory_maximum() {
    let mut c = Calculator::new();
    c.press_keys("1 f SIN COS g R/S").unwrap();
    for _ in 0..448 {
        c.press_keys("1").unwrap();
    }
    assert_eq!(c.memory_status().to_string(), "1 0 64-0");
    assert_display(&mut c, "1", "Error 4");
    assert_eq!(c.program_lines().len(), 448);
}

/// DIM (i) that leaves too few registers for the program is Error 10 and changes
/// nothing (p. 217).
#[test]
fn dim_against_program_is_error_10() {
    let mut c = Calculator::new();
    // Eight bytes take two registers, so dd can be at most 63.
    c.press_keys("g R/S 1 1 1 1 1 1 1 1 g R/S").unwrap();
    assert_eq!(c.memory_status().program_registers, 2);
    assert_error(&mut c, "6 4 f SIN COS", 10);
    assert_eq!(c.highest_register(), 19);
    assert_display(&mut c, "6 3 f SIN COS", "63.0000");
    assert_eq!(c.highest_register(), 63);
    assert_eq!(c.memory_status().to_string(), "63 0 2-6");
    // A register above the program's share can not be reclaimed.
    assert_error(&mut c, "1 EEX 1 0 f SIN COS", 10);
}
