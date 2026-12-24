//! Register, flag and loop-counter operations checked against the HP-15C Owner's
//! Handbook. Page numbers are the printed ones.

mod common;

use common::{
    Numbers, assert_display, assert_error, assert_error_keeps_stack, assert_stack, indirect, reg,
    run_pauses, run_to_stop, storage,
};
use hp15c_core::{Calculator, Digit, Error, Key, Real, RunState, StorageRegister, Value};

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
    assert_error_keeps_stack(&mut c, "STO 2", 3);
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
    assert_eq!(c.register(storage(30)), Err(Error::ImproperRegister));
    assert_eq!(c.register(storage(11)), Err(Error::ImproperRegister));
    assert_eq!(indirect(&c, 9), 8.0);
    c.press_keys("4 0 f SIN COS").unwrap();
    assert_eq!(indirect(&c, 30), 0.0);
    assert_eq!(indirect(&c, 9), 8.0);
    assert_eq!(reg(&c, 5, false), 5.0);
}

/// Direct registers above dd are Error 3 too (p. 217).
#[test]
fn direct_registers_follow_dim() {
    let mut c = Calculator::new();
    c.press_keys("1 0 f SIN COS").unwrap();
    assert_error(&mut c, "7 STO . 5", 3);
    assert_error_keeps_stack(&mut c, "RCL . 5", 3);
    assert_error_keeps_stack(&mut c, "f 4 . 5", 3);
    assert_error_keeps_stack(&mut c, "STO + . 5", 3);
    assert_error_keeps_stack(&mut c, "f 6 . 5", 3);
    assert!(c.register(hp15c_core::Reg::dotted(Digit::D5)).is_err());
    assert_display(&mut c, "7 STO . 0", "7.0000");
    assert_eq!(c.register(storage(10)), Ok(Value::Number(Real::from(7_u8))));
}

/// CLEAR REG zeroes R0 to Rdd and I but leaves dd (p. 76).
#[test]
fn clear_reg_keeps_dd() {
    let mut c = Calculator::new();
    c.press_keys("3 0 f SIN COS 5 STO TAN 2 0 STO TAN 9 STO COS")
        .unwrap();
    assert_eq!(indirect(&c, 20), 9.0);
    c.press_keys("f x<>y").unwrap();
    assert_eq!(c.highest_register(), 30);
    assert_eq!(indirect(&c, 20), 0.0);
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
    assert_eq!(indirect(&c, 65), 42.0);
    assert_eq!(StorageRegister::new(66), None);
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
    assert_error_keeps_stack(&mut c, "RCL COS", 3);
    assert_error_keeps_stack(&mut c, "STO COS", 3);
    assert_error_keeps_stack(&mut c, "f 4 COS", 3);
    assert_error_keeps_stack(&mut c, "RCL * COS", 3);
    assert_error_keeps_stack(&mut c, "STO - COS", 3);
    assert_error_keeps_stack(&mut c, "f 5 COS", 3);
    assert_error_keeps_stack(&mut c, "f 6 COS", 3);
    c.press_keys("6 6 STO TAN 6 5 f SIN COS").unwrap();
    assert_error_keeps_stack(&mut c, "RCL COS", 3);
    c.press_keys("1 EEX 1 0 STO TAN").unwrap();
    assert_error_keeps_stack(&mut c, "RCL COS", 3);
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
    assert_eq!(indirect(&c, 25), -1.00503);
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

/// `Calculator::flag` reads all ten flags: SF and CF directly and through I, complex mode
/// as flag 8 and overflow as flag 9 (pp. 92 and 109).
#[test]
fn flag_reads_every_flag() {
    let set = |c: &Calculator| -> Vec<u8> {
        (0..=9)
            .filter_map(Digit::new)
            .filter(|&d| c.flag(d))
            .map(Digit::get)
            .collect()
    };
    let mut c = Calculator::new();
    assert!(set(&c).is_empty());
    c.press_keys("g 4 0 g 4 7").unwrap();
    assert_eq!(set(&c), [0, 7]);
    c.press_keys("3 STO TAN g 4 TAN g 5 0").unwrap();
    assert_eq!(set(&c), [3, 7]);
    // f I turns on complex mode, which is flag 8.
    c.press_keys("1 ENTER 2 f TAN").unwrap();
    assert_eq!(set(&c), [3, 7, 8]);
    assert_eq!(c.flag(Digit::D8), c.is_complex_mode());
    // An overflow sets flag 9, and the display blinks.
    c.press_keys("g 5 8 9 EEX 9 9 ENTER *").unwrap();
    assert_eq!(set(&c), [3, 7, 9]);
    assert!(c.display().blinking);
}

/// A flag number above 9 in I is Error 6.
#[test]
fn indirect_flag_errors() {
    let mut c = Calculator::new();
    c.press_keys("1 0 STO TAN").unwrap();
    assert_error_keeps_stack(&mut c, "g 4 TAN", 6);
    assert_error_keeps_stack(&mut c, "g 5 TAN", 6);
    assert_error_keeps_stack(&mut c, "g 6 TAN", 6);
    c.press_keys("1 EEX 1 5 STO TAN").unwrap();
    assert_error_keeps_stack(&mut c, "g 4 TAN", 6);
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
    assert_eq!(show("2 . 9", "f 8"), "3.33    -01");
    assert_eq!(show("2 . 9", "f 9"), "333.    -03");
    assert_eq!(show("0", "f 7"), "3.      -01");
    // Below zero acts as 0 (FIX 0) and above 9 acts as 9.
    assert_eq!(show("5 CHS", "f 7"), "3.      -01");
    assert_eq!(show("0 . 5 CHS", "f 7"), "3.      -01");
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
        assert_display(&mut c, keys, " Error  3");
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
            ("STO 0", "002-  44 0"),
            ("g sqrt", "003- 43 11"),
            ("g EEX", "004- 43 26"),
            ("*", "005-    20"),
            ("STO 4", "006-  44 4"),
            ("STO + 1", "007-44,40, 1"),
            ("R/S", "008-    31"),
            ("*", "009-    20"),
            ("f R/S", "010- 42 31"),
            ("STO + 2", "011-44,40, 2"),
            ("RCL 0", "012-  45 0"),
            ("/", "013-    10"),
            ("2", "014-     2"),
            ("*", "015-    20"),
            ("RCL 4", "016-  45 4"),
            ("2", "017-     2"),
            ("*", "018-    20"),
            ("+", "019-    40"),
            ("STO + 3", "020-44,40, 3"),
            ("g GSB", "021- 43 32"),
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
            ("2", "002-     2"),
            ("*", "003-    20"),
            ("9", "004-     9"),
            (".", "005-    48"),
            ("8", "006-     8"),
            ("/", "007-    10"),
            ("sqrt", "008-    11"),
            ("g GSB", "009- 43 32"),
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
            ("5", "002-     5"),
            ("*", "003-    20"),
            ("2", "004-     2"),
            ("+", "005-    40"),
            ("*", "006-    20"),
            ("*", "007-    20"),
            ("*", "008-    20"),
            ("g GSB", "009- 43 32"),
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
            ("BSP", "019-    40"),
            ("g SST g SST g SST", "016-  45 4"),
            ("BSP", "015-    20"),
            ("RCL 2", "016-  45 2"),
            ("GTO CHS 0 1 1", "011-44,40, 2"),
            ("BSP", "010- 42 31"),
            ("g SST g SST", "008-    31"),
            ("BSP", "007-44,40, 1"),
            ("RCL 1", "008-  45 1"),
            ("g SST", "007-44,40, 1"),
            ("BSP", "006-  44 4"),
            ("BSP", "005-    20"),
            ("STO 2", "006-  44 2"),
        ],
    );
    assert_eq!(c.program_lines().len(), 18);
    // SST scrolls forward and wraps from the last line to 000.
    assert_steps(&mut c, &[("GTO CHS 0 1 8", "018- 43 32"), ("SST", "000-")]);
    // Single-step the edited program in Run mode (p. 86): each SST runs one line.
    c.press_keys("g R/S f x<>y").unwrap();
    assert_display(&mut c, "GTO sqrt", "0.0000");
    assert_eq!(c.current_line(), 1);
    assert_display(&mut c, "8 STO 1", "8.0000");
    assert_display(&mut c, "2 . 5", "2.5");
    assert_steps(
        &mut c,
        &[
            ("SST", "2.5000"),
            ("SST", "2.5000"),
            ("SST", "6.2500"),
            ("SST", "3.1416"),
            ("SST", "19.6350"),
        ],
    );
    assert_eq!(c.current_line(), 6);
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
            ("g SST", "003-     3"),
            ("GTO CHS 0 0 0", "000-"),
            ("BSP", "000-"),
            ("GTO CHS 0 0 3", "003-     3"),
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
    assert_display(&mut c, "GTO CHS 0 0 9", " Error  4");
    assert_display(&mut c, "7", "001-     5");
    assert_eq!(c.program_lines().len(), 1);
    assert_display(&mut c, "7", "002-     7");
}

/// Hardware check 45: one `GSB .1` line in an empty program leaves `19 45  1-5`, as
/// `GTO .1` does, so `GSB .n` takes two bytes. A one-byte line (`GSB 1`) leaves
/// `19 45  1-6`.
#[test]
fn gsb_dot_n_takes_two_bytes() {
    for (keys, mem) in [
        ("GTO . 1", "19 45  1-5"),
        ("GSB . 1", "19 45  1-5"),
        ("GSB 1", "19 45  1-6"),
    ] {
        let mut c = Calculator::new();
        c.press_keys("g R/S").unwrap();
        c.press_keys(keys).unwrap();
        assert_display(&mut c, "g RCL", mem);
    }
}

/// MEM, pp. 76-77 and 216, and the pp-b numbers.
#[test]
fn mem_examples() {
    let mut c = Calculator::new();
    assert_display(&mut c, "g RCL", "19 46  0-0");
    // The next key runs normally and is not swallowed.
    assert_display(&mut c, "5", "5");
    assert_display(&mut c, "ENTER 1 f SIN COS", "1.0000");
    assert_display(&mut c, "g RCL", " 1 64  0-0");
    assert_display(&mut c, "1 9 f SIN COS", "19.0000");
    assert_display(&mut c, "RCL SIN COS", "19.0000");
    assert_display(&mut c, "g RCL", "19 46  0-0");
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
    assert_display(&mut c, "g RCL", "19 45  1-6");
    // Seven bytes still fit in that register; the eighth takes another.
    c.press_keys("1 1 1 1 1 1").unwrap();
    assert_display(&mut c, "g RCL", "19 45  1-0");
    c.press_keys("1").unwrap();
    assert_display(&mut c, "g RCL", "19 44  2-6");
    // MEM works in P/R mode too; the program line shows again afterwards.
    c.press_keys("f SST 1").unwrap();
    assert_display(&mut c, "g RCL", "19 44  2-5");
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
    assert_eq!(c.memory_status().to_string(), "19  0 46-0");
    assert_display(&mut c, "1", " Error  4");
    assert_eq!(c.program_lines().len(), 322);
    assert_eq!(c.current_line(), 322);
    // Deleting a line makes room again.
    // The first key only clears the error.
    assert_display(&mut c, "BSP BSP", "321-     1");
    assert_display(&mut c, "1", "322-     1");
}

/// A two-byte line that does not fit is Error 4 even when one byte is free.
#[test]
fn two_byte_line_needs_two_bytes() {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    for _ in 0..321 {
        c.press_keys("1").unwrap();
    }
    assert_display(&mut c, "f 7 2", " Error  4");
    assert_eq!(c.program_lines().len(), 321);
    // The first key only clears the error.
    assert_display(&mut c, "1 1", "322-     1");
}

/// With dd = 1 the program can hold 448 bytes (p. 70).
#[test]
fn program_memory_maximum() {
    let mut c = Calculator::new();
    c.press_keys("1 f SIN COS g R/S").unwrap();
    for _ in 0..448 {
        c.press_keys("1").unwrap();
    }
    assert_eq!(c.memory_status().to_string(), " 1  0 64-0");
    assert_display(&mut c, "1", " Error  4");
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
    assert_eq!(c.memory_status().to_string(), "63  0  2-6");
    // A register above the program's share can not be reclaimed.
    assert_error(&mut c, "1 EEX 1 0 f SIN COS", 10);
}

/// Keys `program` in P/R mode on a fresh calculator, then returns to Run mode at line 000.
#[track_caller]
fn with_program(program: &str) -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("g R/S").unwrap();
    c.press_keys(program).unwrap();
    c.press_keys("g R/S f RDN").unwrap();
    assert_eq!(c.current_line(), 0);
    c
}

/// Program A, the falling object (p. 69): `f A` runs it, and 300.51 gives 7.8313.
#[test]
fn program_a_falling_time() {
    let mut c = with_program("f SST sqrt 2 * 9 . 8 / sqrt g GSB");
    c.press_keys("3 0 0 . 5 1").unwrap();
    assert_eq!(c.run_state(), RunState::Stopped);
    c.press_keys("f sqrt").unwrap();
    assert_eq!(c.run_state(), RunState::Running);
    assert_eq!(c.display().text, " running");
    assert_eq!(c.step(3), RunState::Running);
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "7.8313");
    assert_eq!(c.current_line(), 0);
    // GSB A does the same.
    assert_display(&mut c, "3 0 0 . 5 1 GSB sqrt", " running");
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "7.8313");
}

/// The Horner program B (p. 80): 7 gives 12,691.0000.
#[test]
fn horner_program_runs() {
    let mut c = with_program("f SST ex 5 * 2 + * * * g GSB");
    c.press_keys("7 ENTER ENTER ENTER f ex").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "12,691.0000");
    assert_stack(&c, [12691.0, 7.0, 7.0, 7.0]);
}

/// The can program (pp. 71-74): R/S stops and resumes, and PSE pauses.
#[test]
fn can_program_runs_with_stops_and_pauses() {
    let mut c = Calculator::new();
    load_can_program(&mut c);
    c.press_keys("g R/S f RDN f x<>y").unwrap();
    c.press_keys("2 . 5 f sqrt").unwrap();
    assert_eq!(c.step(1000), RunState::Stopped);
    assert_eq!(c.display().text, "19.6350");
    // R/S on line 008: the program resumes at line 009.
    assert_eq!(c.current_line(), 9);
    c.press_keys("8 R/S").unwrap();
    assert_eq!(c.step(1000), RunState::Paused);
    assert_eq!(c.display().text, "157.0796");
    assert_eq!(c.step(1000), RunState::Stopped);
    assert_eq!(c.display().text, "164.9336");
    assert_eq!(c.current_line(), 0);
    // The program stopped at RTN, so R/S starts at line 000 and runs line 001 (the
    // label). The rest of the run follows pp. 73-74.
    c.press_keys("4 R/S").unwrap();
    assert_eq!(c.run_state(), RunState::Running);
    assert_eq!(c.step(1000), RunState::Stopped);
    assert_eq!(c.display().text, "50.2655");
    assert_display(&mut c, "1 0 . 5 R/S", " running");
    assert_eq!(run_pauses(&mut c), ["527.7876"]);
    assert_eq!(c.display().text, "364.4247");
    assert_display(&mut c, "4 . 5 R/S", " running");
    assert_eq!(run_pauses(&mut c), Vec::<String>::new());
    assert_eq!(c.display().text, "63.6173");
    assert_display(&mut c, "4 R/S", " running");
    assert_eq!(run_pauses(&mut c), ["254.4690"]);
    assert_eq!(c.display().text, "240.3318");
    // The three sums: base areas in R1, volumes in R2, surface areas in R3.
    assert_display(&mut c, "RCL 1", "133.5177");
    assert_display(&mut c, "RCL 2", "939.3362");
    assert_display(&mut c, "RCL 3", "769.6902");
}

/// The isotope-decay loop with a conditional test (pp. 93-94).
#[test]
fn isotope_decay_loop() {
    let mut c = with_program(
        "f SST sqrt RCL 0 f R/S 8 / CHS 2 x<>y yx RCL * 1 f R/S RCL 2 g - 9 g GSB 3 STO + 0 GTO sqrt",
    );
    assert_eq!(c.program_lines().len(), 17);
    c.press_keys("2 STO 0 1 0 0 STO 1 5 0 STO 2 f sqrt")
        .unwrap();
    let pauses = run_pauses(&mut c);
    assert_eq!(
        pauses,
        [
            "2.0000", "84.0896", "5.0000", "64.8420", "8.0000", "50.0000"
        ]
    );
    assert_eq!(c.display().text, "50.0000");
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.current_line(), 0);
}

/// "Do if True" for the 12 tests and for F? (p. 92).
#[test]
fn tests_skip_when_false() {
    // LBL A, 0, x=0?, 7, RTN: the 0 is in X, so the test holds and the 7 runs.
    let mut c = with_program("f SST sqrt 0 g * 7 g GSB");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [7.0, 0.0, 0.0, 0.0]);
    // TEST 1 (x>0?) on a zero is false and skips the 7.
    let mut c = with_program("f SST sqrt 0 g - 1 7 g GSB");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [0.0, 0.0, 0.0, 0.0]);
    // F? 0 runs the next line only if flag 0 is set.
    let mut c = with_program("f SST sqrt 0 g 6 0 7 g GSB");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [0.0, 0.0, 0.0, 0.0]);
    c.press_keys("g 4 0 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [7.0, 0.0, 0.0, 0.0]);
}

/// A subroutine called twice, the secant slope (pp. 102-103).
#[test]
fn secant_slope_subroutine() {
    let mut c = with_program(
        "f SST 9 g 8 STO 0 x<>y STO - 0 GSB . 3 CHS x<>y GSB . 3 + RCL / 0 g GSB \
         f SST . 3 g sqrt g ENTER SIN - g GSB",
    );
    assert_eq!(c.program_lines().len(), 18);
    for (x1, x2, slope) in [
        ("0 . 5 2", "1 . 2 5", "1.1507"),
        ("1 CHS", "1", "-0.8415"),
        ("0 . 8 1", "0 . 9 8", "1.1652"),
    ] {
        c.press_keys(&format!("{x1} ENTER {x2} GSB 9")).unwrap();
        run_to_stop(&mut c);
        assert_eq!(c.display().text, slope);
    }
}

/// Nested subroutines (p. 104): x = 4.3, y = 7.9, z = 1.3, t = 8 give 12.1074.
#[test]
fn nested_subroutines() {
    let mut c = with_program(
        "f SST . 4 g sqrt GSB . 5 GSB . 5 GSB . 5 sqrt g GSB \
         f SST . 5 x<>y g sqrt + g GSB",
    );
    c.press_keys("8 ENTER 1 . 3 ENTER 7 . 9 ENTER 4 . 3 GSB . 4")
        .unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "12.1074");
}

/// Seven pending GSBs are allowed and the eighth is Error 5 (p. 105).
#[test]
fn eighth_nested_gsb_is_error_5() {
    // LBL 1, DSE 0, GSB 1, RTN: R0 sets how many calls nest.
    let mut c = with_program("f SST 1 f 5 0 GSB 1 g GSB");
    c.press_keys("8 STO 0 GSB 1").unwrap();
    run_to_stop(&mut c);
    assert_eq!(reg(&c, 0, false), 0.0);
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.current_line(), 0);
    c.press_keys("9 STO 0 GSB 1").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, " Error  5");
    // The position is the line of the failing GSB, and the next key clears the error.
    assert_eq!(c.current_line(), 3);
    assert_eq!(c.run_state(), RunState::Stopped);
    c.press_keys("ENTER").unwrap();
    assert_eq!(c.display().text, "9.0000");
}

/// A GTO or GSB to a label that is not in the program is Error 4, running or not
/// (p. 78).
#[test]
fn missing_label_is_error_4() {
    let mut c = with_program("f SST 1 GTO 5 g GSB");
    assert_error(&mut c, "GTO 7", 4);
    assert_error(&mut c, "GSB 7", 4);
    assert_eq!(c.run_state(), RunState::Stopped);
    c.press_keys("GSB 1").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, " Error  4");
    assert_eq!(c.current_line(), 2);
    c.press_keys("ENTER").unwrap();
    // An empty program runs and stops at once.
    let mut empty = Calculator::new();
    empty.press_keys("R/S").unwrap();
    run_to_stop(&mut empty);
    assert_eq!(empty.current_line(), 0);
    assert_eq!(empty.display().text, "0.0000");
}

/// GTO from the keyboard moves to the label without running anything (p. 97), searching
/// forward and wrapping.
#[test]
fn keyboard_goto_moves_without_running() {
    let mut c = with_program("f SST 1 5 f SST 2 6 g GSB f SST 1 7 g GSB");
    assert_display(&mut c, "GTO 2", "0.0000");
    assert_eq!(c.current_line(), 3);
    assert_eq!(c.run_state(), RunState::Stopped);
    // The search moves forward from line 3 to the second label 1 (line 6), and from there
    // it wraps around through line 000 to the first one.
    c.press_keys("GTO 1").unwrap();
    assert_eq!(c.current_line(), 6);
    c.press_keys("GTO 1").unwrap();
    assert_eq!(c.current_line(), 1);
    // RTN goes to line 000.
    assert_display(&mut c, "g GSB", "0.0000");
    assert_eq!(c.current_line(), 0);
    // R/S runs from the label.
    c.press_keys("GTO 2 R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "6.0000");
}

/// GTO I: a positive I names a label, a negative I a line (p. 109).
#[test]
fn goto_indirect() {
    // 001: 1, 002: GTO I, 003: 2, 004: 3, 005: R/S.
    let mut c = with_program("1 GTO TAN 2 3 R/S");
    c.press_keys("4 CHS STO TAN R/S").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [3.0, 1.0, -4.0, 0.0]);
    // R/S on the last line leaves the position at line 000.
    assert_eq!(c.current_line(), 0);
    // A line that does not exist, and a label index above 24, are Error 4.
    for i in ["9 CHS", "2 5"] {
        c.press_keys(&format!("{i} STO TAN R/S")).unwrap();
        run_to_stop(&mut c);
        assert_eq!(c.display().text, " Error  4", "I = {i}");
        assert_eq!(c.current_line(), 2);
        c.press_keys("ENTER f RDN").unwrap();
    }
    // I = 20.005 is label A, I = 21 is label B.
    let mut c = with_program("f SST sqrt 1 g GSB f SST ex 2 g GSB");
    c.press_keys("2 1 STO TAN GTO TAN R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "2.0000");
    c.press_keys("2 0 . 0 0 5 STO TAN GSB TAN").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "1.0000");
}

/// ISG drives a loop and skips the line after it once the counter passes the limit
/// (pp. 110-111).
#[test]
fn isg_loop() {
    // LBL A, ISG 1, GTO 0, RTN, LBL 0, 1, STO+2, GTO A.
    let mut c = with_program("f SST sqrt f 6 1 GTO 0 g GSB f SST 0 1 STO + 2 GTO sqrt");
    c.press_keys(". 0 0 5 STO 1 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(reg(&c, 2, false), 5.0);
    assert_eq!(reg(&c, 1, false), 6.005);
}

/// The decay program with a DSE loop counter and GTO I to line 15 (pp. 113-114).
#[test]
fn dse_loop_with_goto_line() {
    let mut c = with_program(
        "f SST sqrt RCL 0 f R/S 8 / CHS 2 x<>y yx RCL * 1 f R/S f 5 2 GTO TAN g GSB \
         3 STO + 0 GTO sqrt",
    );
    assert_eq!(c.program_lines().len(), 17);
    c.press_keys("2 STO 0 1 0 0 STO 1 3 . 0 0 0 0 0 1 STO 2 1 5 CHS STO TAN f sqrt")
        .unwrap();
    let pauses = run_pauses(&mut c);
    assert_eq!(
        pauses,
        [
            "2.0000", "84.0896", "5.0000", "64.8420", "8.0000", "50.0000"
        ]
    );
    assert_eq!(c.run_state(), RunState::Stopped);
}

/// SST in Run mode executes one line at a time (p. 86).
#[test]
fn single_step_in_run_mode() {
    let mut c = Calculator::new();
    load_can_program(&mut c);
    c.press_keys("g R/S f RDN f x<>y GTO sqrt").unwrap();
    assert_eq!(c.current_line(), 1);
    c.press_keys("8 STO 1 2 . 5").unwrap();
    for (line, shown) in [
        (2, "2.5000"),
        (3, "2.5000"),
        (4, "6.2500"),
        (5, "3.1416"),
        (6, "19.6350"),
    ] {
        assert_display(&mut c, "SST", shown);
        assert_eq!(c.current_line(), line);
        assert_eq!(c.run_state(), RunState::Stopped);
    }
    // R/S and PSE just advance: step to the R/S at line 008.
    c.press_keys("SST SST").unwrap();
    assert_eq!(c.current_line(), 8);
    c.press_keys("SST").unwrap();
    assert_eq!(c.current_line(), 9);
    assert_eq!(c.run_state(), RunState::Stopped);
}

/// SST follows branches, pushes and pops returns, and wraps at the end.
#[test]
fn single_step_follows_branches() {
    // 001 LBL A, 002 GSB 1, 003 7, 004 RTN, 005 LBL 1, 006 5, 007 RTN.
    let mut c = with_program("f SST sqrt GSB 1 7 g GSB f SST 1 5 g GSB");
    c.press_keys("GTO sqrt").unwrap();
    for line in [2, 5, 6, 7, 3, 4, 0] {
        c.press_keys("SST").unwrap();
        assert_eq!(c.current_line(), line, "after SST");
    }
    assert_stack(&c, [7.0, 5.0, 0.0, 0.0]);
    // From line 000 SST runs line 001, and the last line wraps through the automatic RTN.
    let mut c = with_program("1 2");
    c.press_keys("SST SST").unwrap();
    assert_eq!(c.current_line(), 0);
    // SST on a digit line leaves the entry open and the next SST on a digit line
    // continues it, so the digits are one number (hardware check 99).
    assert_stack(&c, [12.0, 0.0, 0.0, 0.0]);
    // An error stops on the failing line.
    let mut c = with_program("1 GTO 5");
    c.press_keys("SST SST").unwrap();
    assert_eq!(c.display().text, " Error  4");
    assert_eq!(c.current_line(), 2);
}

/// A key pressed while a program runs halts it and does nothing else (p. 78).
#[test]
fn key_halts_running_program() {
    let mut c = with_program("f SST 1 1 STO + 0 GTO 1");
    c.press_keys("GSB 1").unwrap();
    assert_eq!(c.step(10), RunState::Running);
    let before = reg(&c, 0, false);
    c.press_keys("f").unwrap();
    assert_eq!(c.run_state(), RunState::Stopped);
    assert!(!c.display().annunciators.f);
    assert_eq!(c.step(10), RunState::Stopped);
    assert_eq!(reg(&c, 0, false), before);
    assert_ne!(c.display().text, " running");
    // The key was not executed: the next key is not shifted.
    c.press_keys("1").unwrap();
    assert_eq!(c.display().text, "1");
}

/// PSE returns `Paused` from `step` and the next call continues (p. 70).
#[test]
fn pse_pauses() {
    let mut c = with_program("f SST sqrt 1 f R/S 2 g GSB");
    c.press_keys("f sqrt").unwrap();
    assert_eq!(c.step(100), RunState::Paused);
    assert_eq!(c.run_state(), RunState::Paused);
    assert_eq!(c.display().text, "1.0000");
    assert_eq!(c.step(100), RunState::Stopped);
    assert_eq!(c.display().text, "2.0000");
    // A key while paused halts the program too.
    c.press_keys("f sqrt").unwrap();
    assert_eq!(c.step(100), RunState::Paused);
    c.press(Key::D5);
    assert_eq!(c.run_state(), RunState::Stopped);
    assert_eq!(c.step(100), RunState::Stopped);
}

/// I between -1 and 0 is label 0, not line 000. From the original firmware.
#[test]
fn goto_indirect_with_a_negative_fraction_is_label_0() {
    let mut c = with_program("7 R/S f SST 0 8 R/S");
    c.press_keys(". 5 CHS STO TAN GTO TAN").unwrap();
    assert_eq!(c.current_line(), 3);
    let mut c = with_program("7 R/S");
    c.press_keys(". 5 CHS STO TAN GTO TAN").unwrap();
    assert_eq!(c.display().text, " Error  4");
}

/// SST on a digit in the last line leaves the number open for the keyboard, and the next
/// SST starts a new one. From the original firmware.
#[test]
fn single_step_leaves_the_number_of_the_last_line_open() {
    let mut c = with_program("5 6");
    c.press_keys("8 ENTER SST SST").unwrap();
    assert_eq!(c.display().text, "56");
    c.press_keys("7").unwrap();
    assert_stack(&c, [567.0, 8.0, 0.0, 0.0]);
    let mut c = with_program("5 6");
    c.press_keys("8 ENTER SST SST SST").unwrap();
    assert_eq!(c.display().text, "5");
    assert_stack(&c, [5.0, 56.0, 8.0, 0.0]);
}

/// The automatic RTN after the last line enables stack lift, as a RTN does. From the
/// original firmware.
#[test]
fn running_past_the_end_enables_stack_lift() {
    let mut c = with_program("5 ENTER");
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    c.press_keys("3").unwrap();
    assert_stack(&c, [3.0, 5.0, 5.0, 0.0]);
}

/// A test on the last line that skips goes on at line 001. From the original firmware.
#[test]
fn a_skip_on_the_last_line_goes_to_line_001() {
    let mut c = with_program("f SST 1 g 6 1");
    c.press_keys("GTO 1 SST SST").unwrap();
    assert_eq!(c.current_line(), 1);
    c.press_keys("GSB 1").unwrap();
    assert_eq!(c.step(1000), RunState::Running);
}

/// Stopped past the last line, the position is line 000 and the returns stay pending: the
/// next SST or R/S takes them. From the original firmware.
#[test]
fn stopping_on_the_last_line_keeps_the_pending_return() {
    // 001 GSB 1, 002 9, 003 R/S, 004 LBL 1, 005 5, 006 R/S.
    let mut c = with_program("GSB 1 9 R/S f SST 1 5 R/S");
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.current_line(), 0);
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "002-     9");
    c.release();
    assert_eq!(c.display().text, "9");
    // R/S does the same.
    let mut c = with_program("GSB 1 9 R/S f SST 1 5 R/S");
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "9.0000");
    assert_eq!(c.current_line(), 4);
    // A SOLVE that waits for f(x) shows line 000 and takes X.
    let mut c = with_program("f SST 1 3 - R/S");
    c.press_keys("0 ENTER 4 f / 1").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "-3.0000");
    c.hold(Key::Sst);
    assert_eq!(c.display().text, "000-");
    c.release();
    assert_eq!(c.display().text, "4.0000");
    assert_eq!(c.current_line(), 1);
    for _ in 0..3 {
        c.press_keys("R/S").unwrap();
        run_to_stop(&mut c);
    }
    assert_eq!(c.x().to_f64(), 3.0);
}

/// A program that runs off the end acts as RTN, also from a subroutine.
#[test]
fn automatic_return_at_end_of_memory() {
    let mut c = with_program("f SST sqrt GSB 1 2 g GSB f SST 1 3");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [2.0, 3.0, 0.0, 0.0]);
    assert_eq!(c.current_line(), 0);
    let mut c = with_program("f SST sqrt 4");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "4.0000");
}

/// Consecutive digit lines build one number, and a number still open when the program
/// ends is ended.
#[test]
fn digit_lines_build_numbers() {
    let mut c = with_program("f SST sqrt 1 2 . 5 ENTER 3");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [3.0, 12.5, 0.0, 0.0]);
    // The next typed digit starts a new number.
    c.press_keys("4").unwrap();
    assert_stack(&c, [4.0, 3.0, 12.5, 0.0]);
}

/// USER mode (p. 79): the unshifted A-E keys call the labels, and f gives the functions.
#[test]
fn user_mode_runs_program_by_letter() {
    let mut c = with_program("f SST sqrt 2 * g GSB");
    assert!(!c.display().annunciators.user);
    c.press_keys("f RCL").unwrap();
    assert!(c.display().annunciators.user);
    c.press_keys("5 sqrt").unwrap();
    assert_eq!(c.run_state(), RunState::Running);
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "10.0000");
    // f gives the square root, and g is unchanged.
    assert_display(&mut c, "1 6 f sqrt", "4.0000");
    assert_display(&mut c, "g sqrt", "16.0000");
    // The annunciator and the mode survive an error and ON.
    assert_error(&mut c, "GSB 7", 4);
    assert!(c.display().annunciators.user);
    c.press_keys("ON").unwrap();
    assert!(c.display().annunciators.user);
    c.press_keys("f RCL").unwrap();
    assert!(!c.display().annunciators.user);
    // USER also toggles in P/R mode.
    c.press_keys("g R/S f RCL").unwrap();
    assert!(c.display().annunciators.user);
    c.press_keys("f RCL").unwrap();
    assert!(!c.display().annunciators.user);
}

/// In P/R mode `f A` records `GSB A` (listing `32 11`), and abbreviated sequences still
/// work.
#[test]
fn f_a_records_gsb_a() {
    let mut c = Calculator::new();
    assert_steps(
        &mut c,
        &[
            ("g R/S", "000-"),
            ("f sqrt", "001- 32 11"),
            ("GSB f ex", "002- 32 12"),
            ("f SST f 10x", "003-42,21,13"),
        ],
    );
}

/// A failing keyboard GTO or GSB still ends the number being keyed in.
#[test]
fn keyboard_branch_error_ends_entry() {
    let mut c = Calculator::new();
    assert_display(&mut c, "1 2 GTO 7", " Error  4");
    c.press_keys("ENTER").unwrap();
    assert_display(&mut c, "3", "3");
    assert_display(&mut c, "4 GSB 7", " Error  4");
    c.press_keys("ENTER 5").unwrap();
    assert_eq!(c.display().text, "5");
}

/// PSE on the last line reports `Paused` first; the automatic RTN follows on the next
/// `step`. `step(0)` leaves a paused program alone.
#[test]
fn pse_on_last_line_pauses_before_stopping() {
    let mut c = with_program("f SST sqrt 1 f R/S");
    c.press_keys("f sqrt").unwrap();
    assert_eq!(c.step(100), RunState::Paused);
    assert_eq!(c.display().text, "1.0000");
    assert_eq!(c.step(0), RunState::Paused);
    assert_eq!(c.run_state(), RunState::Paused);
    assert_eq!(c.display().text, "1.0000");
    assert_eq!(c.step(100), RunState::Stopped);
    assert_eq!(c.current_line(), 0);
    assert_eq!(c.display().text, "1.0000");
    // With a pending return, the paused program returns to its caller.
    let mut c = with_program("f SST sqrt GSB 1 2 g GSB f SST 1 1 f R/S");
    c.press_keys("f sqrt").unwrap();
    assert_eq!(c.step(100), RunState::Paused);
    assert_eq!(c.step(100), RunState::Stopped);
    assert_stack(&c, [2.0, 1.0, 0.0, 0.0]);
    // SST on that PSE also ends at line 000.
    let mut c = with_program("1 f R/S");
    c.press_keys("SST SST").unwrap();
    assert_eq!(c.current_line(), 0);
    assert_eq!(c.run_state(), RunState::Stopped);
}

/// 001 LBL A, 002 GSB 1, 003 7, 004 RTN, 005 LBL 1, 006 R/S, 007 RTN. Runs `f A`, which
/// stops inside the subroutine at line 007 with one return pending.
fn stopped_in_subroutine() -> Calculator {
    let mut c = with_program("f SST sqrt GSB 1 7 g GSB f SST 1 R/S g GSB");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.current_line(), 7);
    assert_stack(&c, [0.0; 4]);
    c
}

/// R/S inside a subroutine stops without losing the return; R/S resumes and returns.
#[test]
fn run_stop_in_subroutine_keeps_return() {
    let mut c = stopped_in_subroutine();
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [7.0, 0.0, 0.0, 0.0]);
    assert_eq!(c.current_line(), 0);
}

/// Keyboard GSB, GTO CHS nnn, CLEAR PRGM and a P/R edit each clear the pending returns:
/// the RTN at line 007 then stops instead of returning to line 003.
#[test]
fn return_stack_is_cleared() {
    let mut c = stopped_in_subroutine();
    c.press_keys("GTO CHS 0 0 7 R/S").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [0.0; 4]);

    let mut c = stopped_in_subroutine();
    c.press_keys("GSB 1").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.current_line(), 7);
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [0.0; 4]);

    let mut c = stopped_in_subroutine();
    c.press_keys("f RDN GTO 1 R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.current_line(), 7);
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_stack(&c, [0.0; 4]);

    // Recording a line after line 007, then running that RTN.
    let mut c = stopped_in_subroutine();
    c.press_keys("g R/S g GSB g R/S R/S").unwrap();
    assert_eq!(c.current_line(), 8);
    run_to_stop(&mut c);
    assert_stack(&c, [0.0; 4]);
}

/// An overflow while a program runs does not stop it; flag 9 stays set and the display
/// blinks.
#[test]
fn overflow_in_a_running_program_continues() {
    let mut c = with_program("f SST sqrt 9 EEX 9 9 ENTER * 1");
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "1.0000");
    assert!(c.display().blinking);
    assert_stack(&c, [1.0, 9.999999999e99, 0.0, 0.0]);
}

/// Hardware checks 31 and 31b: in P/R mode a key that does not fit after a pending
/// instruction cancels it and is recorded as itself.
#[test]
fn a_key_that_does_not_fit_is_recorded_in_program_mode() {
    for (keys, shown) in [
        ("f / TAN", "001-    25"),
        ("f * TAN", "001-    25"),
        ("RCL . SIN", "001-    23"),
        ("GTO SIN", "001-    23"),
        ("f 7 SIN", "001-    23"),
    ] {
        let mut calc = Calculator::new();
        assert_display(&mut calc, "g R/S", "000-");
        assert_display(&mut calc, keys, shown);
        assert_eq!(calc.program_lines().len(), 1, "{keys}");
    }
    // Hardware checks 41, 65 and 71: after the f inside the instruction the key is
    // handled as if it followed that f. `GTO f SIN` records nothing and starts DIM, which
    // the √x completes; `GTO f CHS` starts MATRIX, which the 1 completes.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "g R/S", "000-");
    assert_display(&mut calc, "GTO f SIN", "000-");
    assert_display(&mut calc, "sqrt", "001-42,23,11");
    assert_display(&mut calc, "f RDN", "000-");
    assert_display(&mut calc, "GTO f CHS", "000-");
    assert_display(&mut calc, "1", "001-42,16, 1");
    // `STO . SIN 7` records SIN and 7.
    let mut calc = Calculator::new();
    calc.press_keys("g R/S STO . SIN 7").unwrap();
    assert_eq!(
        calc.program_lines(),
        [
            hp15c_core::Op::Monadic(hp15c_core::MonadicFn::Sin),
            hp15c_core::Op::Digit(hp15c_core::Digit::D7)
        ]
    );
    // In Run mode the key is executed: sin 90 = 1.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "9 0 GTO SIN", "1.0000");
}
