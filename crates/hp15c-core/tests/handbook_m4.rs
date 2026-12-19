//! Complex mode and the imaginary stack checked against Section 11 of the HP-15C Owner's
//! Handbook ("Calculating With Complex Numbers"). Page numbers are the printed ones.
//!
//! The Handbook writes the real stack on the left and the imaginary stack on the right.
//! Here `re` and `im` hold `[x, y, z, t]` of each. The second half of the file checks the
//! complex functions against the Handbooks' worked examples.

mod common;

use common::{Numbers, assert_display, assert_stack, key_in_program, reg, run_to_stop};
use hp15c_core::{Calculator, ProgramTextErrorKind, RunState};

/// Asserts the real stack and the imaginary stack, each as `[x, y, z, t]`.
#[track_caller]
fn assert_stacks(calc: &Calculator, re: [f64; 4], im: [f64; 4]) {
    assert_stack(calc, re);
    let i = calc.imaginary_stack().expect("complex mode is on");
    let actual = [
        i.x().to_f64(),
        i.y().to_f64(),
        i.z().to_f64(),
        i.t().to_f64(),
    ];
    assert_eq!(actual, im, "imaginary stack [x, y, z, t]");
}

/// Presses `keys`, then checks the display text and both stacks.
#[track_caller]
fn step(calc: &mut Calculator, keys: &str, text: &str, re: [f64; 4], im: [f64; 4]) {
    assert_display(calc, keys, text);
    assert_stacks(calc, re, im);
}

/// A calculator in complex mode with X = 6 + 8i, Y = 6, Z = 3 + 4i, T = 3 + 4i, built
/// only with `f I`.
fn six_plus_eight_i() -> Calculator {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 2 f TAN 3 ENTER 4 f TAN 6 ENTER 0 f TAN 6 ENTER 8 f TAN")
        .unwrap();
    assert_stacks(&c, [6.0, 6.0, 3.0, 3.0], [8.0, 0.0, 4.0, 4.0]);
    c
}

/// Entering 2 + 3i and 4 + 5i, pp. 122-123. The `+` that follows is step 2.
#[test]
fn enter_two_complex_numbers() {
    let mut c = Calculator::new();
    // The Handbook assumes T = 9, Z = 8, Y = 7, X = 6 with lift enabled.
    assert_display(&mut c, "9 ENTER 8 ENTER 7 ENTER 6 x<>y x<>y", "6.0000");
    assert_stack(&c, [6.0, 7.0, 8.0, 9.0]);
    assert!(!c.is_complex_mode());
    assert!(c.imaginary_stack().is_none());
    assert!(!c.display().annunciators.complex);

    // 2 lifts the real stack; there is no imaginary stack yet.
    assert_display(&mut c, "2", "2");
    assert_stack(&c, [2.0, 6.0, 7.0, 8.0]);
    assert_display(&mut c, "ENTER", "2.0000");
    assert_stack(&c, [2.0, 2.0, 6.0, 7.0]);
    assert_display(&mut c, "3", "3");
    assert_stack(&c, [3.0, 2.0, 6.0, 7.0]);
    assert!(!c.is_complex_mode());

    // f I creates the imaginary stack, moves the 3 into imaginary X and drops the stack.
    step(
        &mut c,
        "f TAN",
        "2.0000",
        [2.0, 6.0, 7.0, 7.0],
        [3.0, 0.0, 0.0, 0.0],
    );
    assert!(c.is_complex_mode());
    assert!(c.display().annunciators.complex);

    // Keying in the second number lifts both stacks and puts a zero in imaginary X.
    step(&mut c, "4", "4", [4.0, 2.0, 6.0, 7.0], [0.0, 3.0, 0.0, 0.0]);
    step(
        &mut c,
        "ENTER",
        "4.0000",
        [4.0, 4.0, 2.0, 6.0],
        [0.0, 0.0, 3.0, 0.0],
    );
    step(&mut c, "5", "5", [5.0, 4.0, 2.0, 6.0], [0.0, 0.0, 3.0, 0.0]);
    step(
        &mut c,
        "f TAN",
        "4.0000",
        [4.0, 2.0, 6.0, 6.0],
        [5.0, 3.0, 0.0, 0.0],
    );

    // f (i) shows imaginary X; the next key runs normally.
    step(
        &mut c,
        "f COS",
        "5.0000",
        [4.0, 2.0, 6.0, 6.0],
        [5.0, 3.0, 0.0, 0.0],
    );
    assert_display(&mut c, "ENTER", "4.0000");
    assert_stacks(&c, [4.0, 4.0, 2.0, 6.0], [5.0, 5.0, 3.0, 0.0]);
}

/// Clearing the real X-register and writing over it, p. 125.
#[test]
fn clearing_real_x() {
    let mut c = six_plus_eight_i();
    // ← clears only real X and disables lift.
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );
    // 7 overwrites the cleared value and leaves imaginary X alone: 7 + 8i.
    step(&mut c, "7", "7", [7.0, 6.0, 3.0, 3.0], [8.0, 0.0, 4.0, 4.0]);

    // CLx (g ←) does the same.
    let mut c = six_plus_eight_i();
    step(
        &mut c,
        "g BSP",
        "0.0000",
        [0.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );
    step(&mut c, "7", "7", [7.0, 6.0, 3.0, 3.0], [8.0, 0.0, 4.0, 4.0]);

    // After ENTER the next number zeroes imaginary X again, so replacing the real part
    // by zero keeps the imaginary part.
    let mut c = six_plus_eight_i();
    c.press_keys("BSP ENTER").unwrap();
    assert_stacks(&c, [0.0, 0.0, 6.0, 3.0], [8.0, 8.0, 0.0, 4.0]);
}

/// Clearing the imaginary X-register with Re⇄Im and ←, p. 126.
#[test]
fn clearing_imaginary_x() {
    let mut c = Calculator::new();
    // Replace -1 - 8i by -1 + 5i.
    c.press_keys("1 CHS ENTER 8 CHS f TAN").unwrap();
    assert_stacks(&c, [-1.0, 0.0, 0.0, 0.0], [-8.0, 0.0, 0.0, 0.0]);
    step(
        &mut c,
        "f -",
        "-8.0000",
        [-8.0, 0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "5",
        "5",
        [5.0, 0.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "f -",
        "-1.0000",
        [-1.0, 0.0, 0.0, 0.0],
        [5.0, 0.0, 0.0, 0.0],
    );

    // Replace -1 + 5i by 4 + 7i: ← clears real X, 4 ENTER writes 4 + 5i into X and Y, and
    // 7 is a new number, so it zeroes imaginary X.
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 0.0, 0.0, 0.0],
        [5.0, 0.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "4 ENTER",
        "4.0000",
        [4.0, 4.0, 0.0, 0.0],
        [5.0, 5.0, 0.0, 0.0],
    );
    step(&mut c, "7", "7", [7.0, 4.0, 0.0, 0.0], [0.0, 5.0, 0.0, 0.0]);
    step(
        &mut c,
        "f TAN",
        "4.0000",
        [4.0, 0.0, 0.0, 0.0],
        [7.0, 0.0, 0.0, 0.0],
    );
}

/// Entering 9 + 8i with ← and Re⇄Im without moving the stack, p. 127. The squaring that
/// follows in the Handbook is step 2.
#[test]
fn enter_with_backspace_and_swap() {
    let mut c = Calculator::new();
    c.press_keys("4 ENTER 7 f TAN").unwrap();
    assert_stacks(&c, [4.0, 0.0, 0.0, 0.0], [7.0, 0.0, 0.0, 0.0]);
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 0.0, 0.0, 0.0],
        [7.0, 0.0, 0.0, 0.0],
    );
    step(&mut c, "8", "8", [8.0, 0.0, 0.0, 0.0], [7.0, 0.0, 0.0, 0.0]);
    step(
        &mut c,
        "f -",
        "7.0000",
        [7.0, 0.0, 0.0, 0.0],
        [8.0, 0.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 0.0, 0.0, 0.0],
        [8.0, 0.0, 0.0, 0.0],
    );
    // Digit entry is not terminated: 9 + 8i is in X and the rest of the stack is as it was.
    step(&mut c, "9", "9", [9.0, 0.0, 0.0, 0.0], [8.0, 0.0, 0.0, 0.0]);
    // f (i) ends digit entry and shows the imaginary part.
    assert_display(&mut c, "f COS", "8.0000");
    assert_stacks(&c, [9.0, 0.0, 0.0, 0.0], [8.0, 0.0, 0.0, 0.0]);
}

/// Entering a real number and a pure imaginary number, pp. 128-129.
#[test]
fn enter_real_and_pure_imaginary() {
    let mut c = Calculator::new();
    // X = 17 + 144i with three other complex numbers below it.
    c.press_keys("1 ENTER 2 f TAN 3 ENTER 4 f TAN 5 ENTER 6 f TAN 1 7 ENTER 1 4 4 f TAN")
        .unwrap();
    assert_stacks(&c, [17.0, 5.0, 3.0, 3.0], [144.0, 6.0, 4.0, 4.0]);

    // Keying in a real number lifts both stacks and zeroes imaginary X.
    step(
        &mut c,
        "4",
        "4",
        [4.0, 17.0, 5.0, 3.0],
        [0.0, 144.0, 6.0, 4.0],
    );
    step(
        &mut c,
        "ENTER",
        "4.0000",
        [4.0, 4.0, 17.0, 5.0],
        [0.0, 0.0, 144.0, 6.0],
    );

    // A pure imaginary number: key in the imaginary part and press Re⇄Im.
    step(
        &mut c,
        "1 0",
        "10",
        [10.0, 4.0, 17.0, 5.0],
        [0.0, 0.0, 144.0, 6.0],
    );
    step(
        &mut c,
        "f -",
        "0.0000",
        [0.0, 4.0, 17.0, 5.0],
        [10.0, 0.0, 144.0, 6.0],
    );
}

/// RCL fills only real X, and zeroes imaginary X, p. 124.
#[test]
fn recall_is_a_new_number() {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 4 f TAN 9 STO 1").unwrap();
    assert_stacks(&c, [9.0, 3.0, 0.0, 0.0], [0.0, 4.0, 0.0, 0.0]);
    // STO acts on real X only and does not change the imaginary stack. RCL lifts both
    // stacks.
    step(
        &mut c,
        "RCL 1",
        "9.0000",
        [9.0, 9.0, 3.0, 0.0],
        [0.0, 0.0, 4.0, 0.0],
    );
    // Imaginary X is zeroed even when it was not zero before.
    let mut c = Calculator::new();
    c.press_keys("8 STO 1 3 ENTER 4 f TAN").unwrap();
    assert_eq!(c.imaginary_stack().unwrap().x().to_f64(), 4.0);
    c.press_keys("STO 2").unwrap();
    assert_eq!(c.imaginary_stack().unwrap().x().to_f64(), 4.0);
    c.press_keys("RCL 1").unwrap();
    assert_eq!(c.x().to_f64(), 8.0);
    assert_eq!(c.imaginary_stack().unwrap().x().to_f64(), 0.0);
    assert_eq!(c.imaginary_stack().unwrap().y().to_f64(), 4.0);
}

/// Storing and recalling with Re⇄Im, p. 130.
#[test]
fn store_and_recall_with_swap() {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 4 f TAN").unwrap();
    // STO 1 f Re⇄Im STO 2, then Re⇄Im again to restore X.
    assert_display(&mut c, "STO 1 f -", "4.0000");
    assert_display(&mut c, "STO 2 f -", "3.0000");
    assert_stacks(&c, [3.0, 0.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0]);
    assert_eq!(common::reg(&c, 1, false), 3.0);
    assert_eq!(common::reg(&c, 2, false), 4.0);

    // RCL 1 RCL 2 f I rebuilds the number, lifting the stack as it goes.
    let mut c = Calculator::new();
    c.press_keys("3 STO 1 4 STO 2").unwrap();
    assert_stack(&c, [4.0, 3.0, 0.0, 0.0]);
    step(
        &mut c,
        "RCL 1 RCL 2 f TAN",
        "3.0000",
        [3.0, 4.0, 3.0, 3.0],
        [4.0, 0.0, 0.0, 0.0],
    );

    // The recall that leaves the rest of the stack alone: RCL 2, Re⇄Im, ←, RCL 1.
    let mut c = Calculator::new();
    c.press_keys("3 STO 1 4 STO 2 7 ENTER 8 f TAN").unwrap();
    assert_stacks(&c, [7.0, 4.0, 3.0, 3.0], [8.0, 0.0, 0.0, 0.0]);
    step(
        &mut c,
        "RCL 2",
        "4.0000",
        [4.0, 7.0, 4.0, 3.0],
        [0.0, 8.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "f -",
        "0.0000",
        [0.0, 7.0, 4.0, 3.0],
        [4.0, 8.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "BSP",
        "0.0000",
        [0.0, 7.0, 4.0, 3.0],
        [4.0, 8.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "RCL 1",
        "3.0000",
        [3.0, 7.0, 4.0, 3.0],
        [4.0, 8.0, 0.0, 0.0],
    );
}

/// The stack operations move both stacks (p. 131), and CHS changes only real X (p. 124).
#[test]
fn stack_operations_move_both_stacks() {
    let mut c = six_plus_eight_i();
    // x<>y exchanges both.
    step(
        &mut c,
        "x<>y",
        "6.0000",
        [6.0, 6.0, 3.0, 3.0],
        [0.0, 8.0, 4.0, 4.0],
    );
    // R↓ rolls both.
    step(
        &mut c,
        "RDN",
        "6.0000",
        [6.0, 3.0, 3.0, 6.0],
        [8.0, 4.0, 4.0, 0.0],
    );
    // R↑ undoes it.
    step(
        &mut c,
        "g RDN",
        "6.0000",
        [6.0, 6.0, 3.0, 3.0],
        [0.0, 8.0, 4.0, 4.0],
    );
    // CHS changes real X only.
    let mut c = six_plus_eight_i();
    step(
        &mut c,
        "CHS",
        "-6.0000",
        [-6.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );
}

/// A function that sets LASTx saves both parts of X, and LSTx recalls both (p. 131).
/// The expected √(9 + 5i) comes from `cmath.sqrt(9+5j)`.
#[test]
fn last_x_holds_both_parts() {
    let mut c = Calculator::new();
    c.press_keys("9 ENTER 5 f TAN").unwrap();
    assert_stacks(&c, [9.0, 0.0, 0.0, 0.0], [5.0, 0.0, 0.0, 0.0]);
    // √x acts on both parts: LASTx is 9 + 5i.
    step(
        &mut c,
        "sqrt",
        "3.1061",
        [3.106093217, 0.0, 0.0, 0.0],
        [0.8048695984, 0.0, 0.0, 0.0],
    );
    assert_eq!(c.last_x().to_f64(), 9.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 5.0);
    // Recalling LASTx lifts both stacks and recalls both parts.
    step(
        &mut c,
        "g ENTER",
        "9.0000",
        [9.0, 3.106093217, 0.0, 0.0],
        [5.0, 0.8048695984, 0.0, 0.0],
    );
}

/// A two-number function drops both stacks and puts the complex result in X (p. 131):
/// (1 + 2i) + (3 + 4i) = 4 + 6i.
#[test]
fn two_number_function_drops_both_stacks() {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 2 f TAN 3 ENTER 4 f TAN").unwrap();
    assert_stacks(&c, [3.0, 1.0, 0.0, 0.0], [4.0, 2.0, 0.0, 0.0]);
    step(
        &mut c,
        "+",
        "4.0000",
        [4.0, 0.0, 0.0, 0.0],
        [6.0, 0.0, 0.0, 0.0],
    );
    assert_eq!(c.last_x().to_f64(), 3.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 4.0);
}

/// Check 51 in docs/checks-round3.md, measured on an original HP-15C (2026-12-12): in
/// complex mode CLEAR Σ zeroes the real X, Y, Z and T and leaves the imaginary stack alone.
#[test]
fn clear_sigma_leaves_the_imaginary_stack() {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 2 S+ 5 ENTER 6 f TAN").unwrap();
    c.press_keys("f GSB").unwrap();
    assert_parts(&mut c, "0.0000", "6.0000");
    assert_stacks(&c, [0.0, 0.0, 0.0, 0.0], [6.0, 0.0, 0.0, 0.0]);
    c.press_keys("x<>y").unwrap();
    assert_parts(&mut c, "0.0000", "0.0000");
    // The sums are cleared too.
    for r in 2..=7 {
        assert_eq!(reg(&c, r, false), 0.0);
    }
}

/// SF 8 and CF 8 switch complex mode, and CF 8 discards the imaginary stack.
#[test]
fn flag_8_switches_complex_mode() {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 4").unwrap();
    assert_display(&mut c, "g 4 8", "4.0000");
    assert!(c.is_complex_mode());
    assert!(c.display().annunciators.complex);
    assert_stacks(&c, [4.0, 3.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]);
    // f I builds 3 + 4i from Y and X.
    c.press_keys("f TAN").unwrap();
    assert_stacks(&c, [3.0, 0.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0]);

    // CF 8 leaves complex mode and the imaginary stack is gone.
    assert_display(&mut c, "g 5 8", "3.0000");
    assert!(!c.is_complex_mode());
    assert!(c.imaginary_stack().is_none());
    assert!(!c.display().annunciators.complex);
    // A new imaginary stack starts at zero: imaginary X is 0, not 4.
    assert_display(&mut c, "f -", "0.0000");
    assert_stacks(&c, [0.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0]);

    // Re⇄Im alone turns complex mode on too.
    let mut c = Calculator::new();
    assert_display(&mut c, "6 f -", "0.0000");
    assert!(c.is_complex_mode());
    assert_stacks(&c, [0.0, 0.0, 0.0, 0.0], [6.0, 0.0, 0.0, 0.0]);
}

/// Complex mode takes 5 registers from the pool; with fewer free it is Error 10 and
/// nothing changes.
#[test]
fn complex_mode_needs_five_free_registers() {
    // dd = 61 takes 60 of the 64 registers, so only 4 are free.
    for keys in ["f TAN", "f -", "g 4 8"] {
        let mut c = Calculator::new();
        c.press_keys("6 1 f SIN COS 2 ENTER 3").unwrap();
        assert_eq!(c.highest_register(), 61);
        let before = [c.x(), c.y(), c.z(), c.t()];
        assert_display(&mut c, keys, " Error 10");
        assert!(!c.is_complex_mode(), "{keys}");
        assert!(c.imaginary_stack().is_none(), "{keys}");
        assert_eq!([c.x(), c.y(), c.z(), c.t()], before, "{keys}");
        // The next key only clears the error, and complex mode is still off.
        c.press_keys("ON").unwrap();
        assert!(!c.is_complex_mode());
        assert_display(&mut c, "ENTER", "3.0000");
    }

    // dd = 60 leaves exactly 5.
    let mut c = Calculator::new();
    assert_display(&mut c, "6 0 f SIN COS", "60.0000");
    assert_display(&mut c, "g RCL", "60  5  0-0");
    c.press_keys("f -").unwrap();
    assert!(c.is_complex_mode());
    assert_display(&mut c, "g RCL", "60  0  0-0");

    // A function that is already in complex mode may not grow data past the pool.
    assert_display(&mut c, "6 1 f SIN COS", " Error 10");
    c.press_keys("ENTER").unwrap();
    assert_eq!(c.highest_register(), 60);
}

/// MEM shows the 5 registers of the complex stack as taken.
#[test]
fn mem_counts_the_complex_stack() {
    let mut c = Calculator::new();
    assert_display(&mut c, "g RCL", "19 46  0-0");
    c.press_keys("f -").unwrap();
    assert_display(&mut c, "g RCL", "19 41  0-0");
    c.press_keys("g 5 8").unwrap();
    assert_display(&mut c, "g RCL", "19 46  0-0");
}

/// Program memory and the complex stack share the pool, in both directions.
#[test]
fn program_memory_and_complex_stack_share_the_pool() {
    // dd = 60 and complex mode use the whole pool, so a program line is Error 4.
    let mut c = Calculator::new();
    c.press_keys("6 0 f SIN COS f -").unwrap();
    assert_display(&mut c, "g R/S", "000-");
    assert_display(&mut c, "1", " Error  4");
    // The next key only clears the error.
    c.press_keys("ON g R/S").unwrap();
    assert!(!c.is_program_mode());
    assert!(c.program_lines().is_empty());

    // Without complex mode the same line fits, and then complex mode does not.
    let mut c = Calculator::new();
    c.press_keys("6 0 f SIN COS g R/S 1 g R/S").unwrap();
    assert_eq!(c.program_lines().len(), 1);
    assert_display(&mut c, "f -", " Error 10");
    assert!(!c.is_complex_mode());

    // Loading program text counts the complex stack.
    let mut c = Calculator::new();
    c.press_keys("6 0 f SIN COS f -").unwrap();
    let err = c.load_program("001- 1\n").unwrap_err();
    assert!(
        matches!(err.kind, ProgramTextErrorKind::DoesNotFit { .. }),
        "{err}"
    );
    c.press_keys("g 5 8").unwrap();
    c.load_program("001- 1\n").unwrap();
    assert_eq!(c.program_lines().len(), 1);
}

/// `(i)` shows imaginary X until the next key, which then runs normally.
#[test]
fn show_imaginary_gives_way_to_the_next_key() {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 4 f TAN").unwrap();
    assert_display(&mut c, "f COS", "4.0000");
    // The next key is not swallowed: ENTER runs and shows real X again.
    assert_display(&mut c, "ENTER", "3.0000");
    assert_stacks(&c, [3.0, 3.0, 0.0, 0.0], [4.0, 4.0, 0.0, 0.0]);
    // The display format applies.
    assert_display(&mut c, "f 7 2", "3.00");
    assert_display(&mut c, "f COS", "4.00");

    // A digit key after (i) starts a new number.
    assert_display(&mut c, "7", "7");
    // (i) ends digit entry and shows imaginary X, which the new number zeroed.
    assert_display(&mut c, "f COS", "0.00");
    // The next digit starts a new number rather than extending 7, and lift is enabled.
    assert_display(&mut c, "5", "5");
    assert_eq!(c.y().to_f64(), 7.0);
    // (i) leaves stack lift alone: after ENTER the next number overwrites X.
    c.press_keys("ENTER f COS").unwrap();
    assert_display(&mut c, "6", "6");
    assert_eq!(c.y().to_f64(), 5.0);
}

/// `(i)` is Error 3 outside complex mode and does nothing in program mode.
#[test]
fn show_imaginary_outside_complex_mode() {
    let mut c = Calculator::new();
    c.press_keys("5 ENTER").unwrap();
    assert_display(&mut c, "f COS", " Error  3");
    assert_stack(&c, [5.0, 5.0, 0.0, 0.0]);
    assert_display(&mut c, "ENTER", "5.0000");

    // In program mode nothing is recorded and nothing is shown.
    c.press_keys("f -").unwrap();
    assert_display(&mut c, "g R/S", "000-");
    assert_display(&mut c, "f COS", "000-");
    assert!(c.program_lines().is_empty());
    assert_display(&mut c, "g R/S", "0.0000");
}

/// `I` and `Re⇄Im` are one-byte program lines that run.
#[test]
fn programs_with_complex_instructions() {
    let mut c = Calculator::new();
    // LBL A, I, Re⇄Im, RTN.
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("f TAN", "42 25"),
            ("f -", "42 30"),
            ("g GSB", "43 32"),
        ],
    );
    assert!(!c.is_complex_mode());
    assert_eq!(c.memory_status().to_string(), "19 45  1-3");

    c.press_keys("2 ENTER 3 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "3.0000");
    assert!(c.is_complex_mode());
    assert_stacks(&c, [3.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]);
    assert_eq!(c.memory_status().to_string(), "19 40  1-3");

    // The text format round-trips them.
    let text = c.save_program();
    assert!(text.contains("42 25  # I\n"), "{text}");
    assert!(text.contains("42 30  # Re⇄Im\n"), "{text}");
    let mut other = Calculator::new();
    other.load_program(&text).unwrap();
    assert_eq!(other.program_lines(), c.program_lines());
    assert_eq!(other.save_program(), text);
}

/// SF 8 in a program turns complex mode on, or stops with Error 10 if the pool is short.
#[test]
fn set_flag_8_in_a_program() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 4 8", "43, 4, 8"),
            ("g GSB", "43 32"),
        ],
    );
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert!(c.is_complex_mode());
    assert_eq!(c.run_state(), RunState::Stopped);

    // dd = 61 and a 4-byte program leave 3 registers.
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 4 8", "43, 4, 8"),
            ("g GSB", "43 32"),
        ],
    );
    c.press_keys("6 1 f SIN COS f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, " Error 10");
    assert!(!c.is_complex_mode());
    assert_eq!(c.run_state(), RunState::Stopped);
}

/// `F? 8` tests complex mode: the next line runs only when the flag is set.
#[test]
fn test_flag_8_in_a_program() {
    let mut c = Calculator::new();
    // LBL A, F? 8, 7, RTN.
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 6 8", "43, 6, 8"),
            ("7", "7"),
            ("g GSB", "43 32"),
        ],
    );
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.x().to_f64(), 0.0);
    c.press_keys("g 4 8 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.x().to_f64(), 7.0);
}

// ---------------------------------------------------------------------------------------
// The complex functions.
// ---------------------------------------------------------------------------------------

/// The displayed real part, then the displayed imaginary part, which `f (i)` shows until
/// the next key (Owner's Handbook p. 122, where the key is held).
fn shown_parts(calc: &mut Calculator) -> (String, String) {
    let re = calc.display().text;
    calc.press_keys("f COS").unwrap();
    (re, calc.display().text)
}

/// Asserts the two displayed parts of X.
#[track_caller]
fn assert_parts(calc: &mut Calculator, re: &str, im: &str) {
    assert_eq!(shown_parts(calc), (re.to_string(), im.to_string()));
}

/// Adding 2 + 3i and 4 + 5i, p. 122: the sum is 6 + 8i and both stacks drop.
#[test]
fn add_two_complex_numbers() {
    let mut c = Calculator::new();
    c.press_keys("9 ENTER 8 ENTER 7 ENTER 6 x<>y x<>y").unwrap();
    c.press_keys("2 ENTER 3 f TAN 4 ENTER 5 f TAN").unwrap();
    assert_display(&mut c, "+", "6.0000");
    // The Handbook's stack diagram: real X 6 with 6 in Y, Z and T; imaginary X 8 over zeros.
    assert_stacks(&c, [6.0, 6.0, 6.0, 6.0], [8.0, 0.0, 0.0, 0.0]);
    assert_eq!(shown_parts(&mut c).1, "8.0000");
    // LASTx holds the second number.
    assert_eq!(c.last_x().to_f64(), 4.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 5.0);
}

/// The square of 9 + 8i, p. 127, entered with ← and Re⇄Im.
#[test]
fn square_of_nine_plus_eight_i() {
    let mut c = Calculator::new();
    c.press_keys("BSP 8 f - BSP 9").unwrap();
    assert_stacks(&c, [9.0, 0.0, 0.0, 0.0], [8.0, 0.0, 0.0, 0.0]);
    // x² is g √x: (9 + 8i)² = 17 + 144i.
    assert_display(&mut c, "g sqrt", "17.0000");
    assert_parts(&mut c, "17.0000", "144.0000");
    assert_eq!(c.last_x().to_f64(), 9.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 8.0);
}

/// The characteristic impedance Z0 = √(A/B) of a ladder network, p. 132, with
/// A = 1.2 + 4.7i and B = 2.7 + 3.2i.
#[test]
fn ladder_network_impedance() {
    let mut c = Calculator::new();
    c.press_keys("1 . 2 ENTER 4 . 7 f TAN").unwrap();
    assert_display(&mut c, "2 . 7 ENTER 3 . 2 f TAN", "2.7000");
    assert_display(&mut c, "/", "1.0428");
    assert_display(&mut c, "sqrt", "1.0491");
    assert_parts(&mut c, "1.0491", "0.2406");
}

/// The arc sine of 2.404, p. 133: an Error 0 for a real number until flag 8 is set.
#[test]
fn arcsine_of_2_404() {
    let mut c = Calculator::new();
    assert_display(&mut c, "2 . 4 0 4 g SIN", " Error  0");

    let mut c = Calculator::new();
    assert_display(&mut c, "2 . 4 0 4", "2.404");
    // SF 8 activates complex mode without disturbing the stack.
    assert_display(&mut c, "g 4 8", "2.4040");
    assert!(c.is_complex_mode());
    assert_display(&mut c, "g SIN", "1.5708");
    assert_parts(&mut c, "1.5708", "-1.5239");
}

/// 2(cos 65° + i sin 65°) + 3(cos 40° + i sin 40°) in polar form, p. 135.
#[test]
fn polar_sum() {
    let mut c = Calculator::new();
    // Degrees mode for the conversions, then 2∠65° into rectangular form.
    assert_display(&mut c, "g 7", "0.0000");
    assert_display(&mut c, "2 ENTER", "2.0000");
    assert_display(&mut c, "6 5 f TAN", "2.0000");
    assert!(c.display().annunciators.complex);
    assert_display(&mut c, "f 1", "0.8452");
    // 3∠40° likewise, then add and convert the sum back.
    assert_display(&mut c, "3 ENTER", "3.0000");
    assert_display(&mut c, "4 0 f TAN", "3.0000");
    assert_display(&mut c, "f 1", "2.2981");
    assert_display(&mut c, "+", "3.1434");
    assert_display(&mut c, "g 1", "4.8863");
    assert_parts(&mut c, "4.8863", "49.9612");
}

/// →P and →R in Complex mode use only X and leave the rest of the stack alone, and →R of
/// 180° is exactly −r + 0i (Advanced Functions Handbook p. 58).
#[test]
fn polar_conversions_use_only_x() {
    let mut c = Calculator::new();
    c.press_keys("g 7 7 ENTER 8 ENTER 2 ENTER 1 8 0 f TAN")
        .unwrap();
    assert_stacks(&c, [2.0, 8.0, 7.0, 7.0], [180.0, 0.0, 0.0, 0.0]);
    // →R: 2∠180° is −2 + 0i exactly; Y, Z and T are untouched.
    assert_display(&mut c, "f 1", "-2.0000");
    assert_stacks(&c, [-2.0, 8.0, 7.0, 7.0], [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(c.last_x().to_f64(), 2.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 180.0);
    // →P brings it back: r = 2 and θ = 180°.
    assert_display(&mut c, "g 1", "2.0000");
    assert_stacks(&c, [2.0, 8.0, 7.0, 7.0], [180.0, 0.0, 0.0, 0.0]);
    // 3 + 4i in grads: r = 5 and θ = 59.0334 grad.
    c.press_keys("g 9 3 ENTER 4 f TAN g 1").unwrap();
    assert_parts(&mut c, "5.0000", "59.0334");
}

/// Problem 1, p. 136: 2i(−8 + 6i)³ / ((4 − 2√5 i)(2 − 4√5 i)) = 9.3982 − 35.1344i.
#[test]
fn problem_1_complex_expression() {
    let mut c = Calculator::new();
    // 2i, then −8 + 6i and its cube.
    assert_display(&mut c, "2 f -", "0.0000");
    assert_display(&mut c, "8 CHS ENTER", "-8.0000");
    assert_display(&mut c, "6 f TAN", "-8.0000");
    assert_display(&mut c, "3 yx", "352.0000");
    assert_parts(&mut c, "352.0000", "936.0000");
    assert_display(&mut c, "*", "-1,872.0000");
    // 4 − 2√5 i, then the first division.
    assert_display(&mut c, "4 ENTER 5 sqrt", "2.2361");
    assert_display(&mut c, "2 CHS *", "-4.4721");
    assert_display(&mut c, "f TAN", "4.0000");
    assert_display(&mut c, "/", "-295.4551");
    // 2 − 4√5 i and the last division.
    assert_display(&mut c, "2 ENTER 5 sqrt", "2.2361");
    assert_display(&mut c, "4 CHS *", "-8.9443");
    assert_display(&mut c, "f TAN", "2.0000");
    assert_display(&mut c, "/", "9.3982");
    assert_parts(&mut c, "9.3982", "-35.1344");
}

/// The ln Γ program, Advanced Functions Handbook pp. 56-58: for a real argument and,
/// in Complex mode, for 1 + 5i, with ln Γ(1 + 5i) = −6.130324145 + 3.815898575i.
#[test]
fn ln_gamma_program() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("6", "6"),
            ("STO TAN", "44 25"),
            ("x<>y", "34"),
            ("ENTER", "36"),
            ("ENTER", "36"),
            ("ENTER", "36"),
            ("RCL 6", "45  6"),
            ("f SST 1", "42,21, 1"),
            ("+", "40"),
            ("RCL COS", "45 24"),
            ("x<>y", "34"),
            ("/", "10"),
            ("f 5 TAN", "42, 5,25"),
            ("GTO 1", "22  1"),
            ("RCL 0", "45  0"),
            ("+", "40"),
            ("x<>y", "34"),
            ("-", "30"),
            ("g ENTER", "43 36"),
            ("g ex", "43 12"),
            ("g ENTER", "43 36"),
            (".", "48"),
            ("5", "5"),
            ("-", "30"),
            ("*", "20"),
            ("+", "40"),
            ("g GSB", "43 32"),
        ],
    );
    // The constants a0 to a6 go in R0 to R6.
    c.press_keys("2 g EEX * g ex 2 / STO 0").unwrap();
    assert_display(&mut c, "1 2 1/x STO 1", "0.0833");
    c.press_keys("3 0 1/x STO 2 5 3 ENTER 2 1 0 / STO 3")
        .unwrap();
    c.press_keys("1 9 5 ENTER 3 7 1 / STO 4").unwrap();
    c.press_keys("1 . 0 1 1 5 2 3 0 6 8 STO 5").unwrap();
    c.press_keys("1 . 5 1 7 4 7 3 6 4 9 STO 6").unwrap();

    // ln Γ(4.2) = ln(3.2!) in 4 and in 10 digits.
    c.press_keys("4 . 2 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "2.0486");
    c.press_keys("f 7 9").unwrap();
    assert_eq!(c.display().text, "2.048555637");
    c.press_keys("3 . 2 f 0").unwrap();
    assert_eq!(c.display().text, "7.756689536");
    assert_display(&mut c, "g ex", "2.048555637");

    // ln Γ(1 + 5i): both parts are right to 10 digits.
    c.press_keys("1 ENTER 5 f TAN").unwrap();
    assert!(c.is_complex_mode());
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "-6.130324145", "3.815898575");
}

/// In Complex mode, real numbers give the same answers (Owner's Handbook p. 130).
#[test]
fn real_numbers_in_complex_mode() {
    let mut c = Calculator::new();
    assert_display(&mut c, "g 4 8", "0.0000");
    // 2³ is exactly 8 with imaginary part 0, and √16 is 4.
    assert_display(&mut c, "2 ENTER 3 yx", "8.0000");
    assert_parts(&mut c, "8.0000", "0.0000");
    assert_display(&mut c, "1 6 sqrt", "4.0000");
    assert_parts(&mut c, "4.0000", "0.0000");
    // The trigonometric functions use radians whatever the angle mode.
    c.press_keys("g 7 1 SIN").unwrap();
    assert_parts(&mut c, "0.8415", "0.0000");
    // √−5 is 0 + 2.2361i; LN −1 is 0 + 3.1416i.
    c.press_keys("5 CHS sqrt").unwrap();
    assert_parts(&mut c, "0.0000", "2.2361");
    c.press_keys("1 CHS g ex").unwrap();
    assert_parts(&mut c, "0.0000", "3.1416");
    // Outside complex mode the same keys are errors again: CF 8.
    c.press_keys("g 5 8").unwrap();
    assert!(!c.is_complex_mode());
    assert_display(&mut c, "5 CHS sqrt", " Error  0");
}

/// The snapshot of everything an undefined function must leave alone.
fn snapshot(c: &Calculator) -> ([f64; 4], Option<[f64; 5]>, f64) {
    let i = c.imaginary_stack().map(|i| {
        [
            i.x().to_f64(),
            i.y().to_f64(),
            i.z().to_f64(),
            i.t().to_f64(),
            i.last_x().to_f64(),
        ]
    });
    (
        [
            c.x().to_f64(),
            c.y().to_f64(),
            c.z().to_f64(),
            c.t().to_f64(),
        ],
        i,
        c.last_x().to_f64(),
    )
}

/// A complex function saves both parts of X in LASTx, and LSTx recalls both parts.
#[test]
fn last_x_holds_both_parts_after_a_function() {
    let mut c = Calculator::new();
    c.press_keys("5 ENTER 3 ENTER 4 f TAN").unwrap();
    // ABS is |3 + 4i| = 5 with imaginary part 0.
    assert_display(&mut c, "g CHS", "5.0000");
    assert_eq!(c.imaginary_stack().unwrap().x().to_f64(), 0.0);
    assert_eq!(c.last_x().to_f64(), 3.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 4.0);
    assert_display(&mut c, "g ENTER", "3.0000");
    assert_eq!(c.imaginary_stack().unwrap().x().to_f64(), 4.0);
    assert_eq!(c.y().to_f64(), 5.0);
}

/// An undefined point is Error 0 and changes nothing, LASTx included: 1/0, ÷ by 0, LN 0,
/// LOG 0, 0⁰, and the poles of TAN⁻¹ (±i) and TANH⁻¹ (±1).
#[test]
fn undefined_points_are_errors() {
    // X = 0 + 0i with 7 + 3i below it, so a drop would show.
    let zero = "7 ENTER 3 f TAN 0 ENTER 0 f TAN";
    for keys in ["1/x", "g ex", "g 10x", "/"] {
        let mut c = Calculator::new();
        c.press_keys(zero).unwrap();
        let before = snapshot(&c);
        assert_display(&mut c, keys, " Error  0");
        assert_eq!(snapshot(&c), before, "after {keys}");
    }
    // TAN⁻¹(i) and TAN⁻¹(−i): g TAN.
    for setup in ["0 ENTER 1 f TAN", "0 ENTER 1 CHS f TAN"] {
        let mut c = Calculator::new();
        c.press_keys(setup).unwrap();
        let before = snapshot(&c);
        assert_display(&mut c, "g TAN", " Error  0");
        assert_eq!(snapshot(&c), before);
    }
    // TANH⁻¹(1) and TANH⁻¹(−1): g GTO TAN, with flag 8 set.
    for setup in ["g 4 8 1", "g 4 8 1 CHS"] {
        let mut c = Calculator::new();
        c.press_keys(setup).unwrap();
        let before = snapshot(&c);
        assert_display(&mut c, "g GTO TAN", " Error  0");
        assert_eq!(snapshot(&c), before);
    }
    // 0⁰ and 0 to a power with a negative real part; y⁰ = 1 for any other y.
    for setup in ["g 4 8 0 ENTER 0", "g 4 8 0 ENTER 1 CHS"] {
        let mut c = Calculator::new();
        c.press_keys(setup).unwrap();
        let before = snapshot(&c);
        assert_display(&mut c, "yx", " Error  0");
        assert_eq!(snapshot(&c), before);
    }
    // 0 to a power with a positive real part is 0 (unverified).
    let mut c = Calculator::new();
    c.press_keys("g 4 8 0 ENTER 2").unwrap();
    assert_display(&mut c, "yx", "0.0000");
}

/// Overflow in one component clamps it and sets flag 9.
#[test]
fn overflow_sets_flag_9() {
    let mut c = Calculator::new();
    c.press_keys("1 EEX 5 0 ENTER 1 EEX 5 0 f TAN").unwrap();
    assert!(!c.display().blinking);
    // (1E50 + 1E50i)² = 0 + 2E100i: the imaginary part clamps.
    assert_display(&mut c, "g sqrt", "0.0000");
    assert!(c.display().blinking);
    assert_parts(&mut c, "0.0000", "9.999999 99");
}

/// The four conditional tests that work in the complex sense, and TEST 1 (x>0), which
/// ignores the imaginary stack (Owner's Handbook p. 132). Each label runs one test and then
/// a 7, which only runs when the test is true.
#[test]
fn complex_conditional_tests() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g *", "43 20"),
            ("7", "7"),
            ("g GSB", "43 32"),
            ("f SST ex", "42,21,12"),
            ("g - 0", "43,30, 0"),
            ("7", "7"),
            ("g GSB", "43 32"),
            ("f SST 10x", "42,21,13"),
            ("g - 5", "43,30, 5"),
            ("7", "7"),
            ("g GSB", "43 32"),
            ("f SST yx", "42,21,14"),
            ("g - 6", "43,30, 6"),
            ("7", "7"),
            ("g GSB", "43 32"),
            ("f SST 1/x", "42,21,15"),
            ("g - 1", "43,30, 1"),
            ("7", "7"),
            ("g GSB", "43 32"),
        ],
    );
    // A one-digit number as keys: "-3" is `3 CHS`.
    let number = |n: &str| match n.strip_prefix('-') {
        Some(digit) => format!("{digit} CHS"),
        None => n.to_string(),
    };
    // Enters Y = (y.0, y.1) and X = (x.0, x.1) with I, then runs a label (`f A`..`f E`).
    let mut ran = |y: (&str, &str), x: (&str, &str), label: &str| {
        let keys = format!(
            "{} ENTER {} f TAN {} ENTER {} f TAN",
            number(y.0),
            number(y.1),
            number(x.0),
            number(x.1)
        );
        c.press_keys(&keys).unwrap();
        c.press_keys(label).unwrap();
        run_to_stop(&mut c);
        let ran = c.x().to_f64() == 7.0;
        // CLEAR Σ zeroes the real stack; each case keys in its own imaginary parts.
        c.press_keys("f GSB").unwrap();
        ran
    };
    let none = ("0", "0");
    // x=0 compares X with 0 + 0i.
    assert!(ran(none, ("0", "0"), "f sqrt"));
    assert!(!ran(none, ("0", "3"), "f sqrt"));
    assert!(!ran(none, ("2", "0"), "f sqrt"));
    // x≠0.
    assert!(ran(none, ("0", "3"), "f ex"));
    assert!(ran(none, ("2", "0"), "f ex"));
    assert!(!ran(none, ("0", "0"), "f ex"));
    // x=y compares both parts: equal real parts are not enough.
    assert!(ran(("2", "3"), ("2", "3"), "f 10x"));
    assert!(!ran(("2", "5"), ("2", "3"), "f 10x"));
    assert!(!ran(("4", "3"), ("2", "3"), "f 10x"));
    // x≠y.
    assert!(ran(("2", "5"), ("2", "3"), "f yx"));
    assert!(ran(("4", "3"), ("2", "3"), "f yx"));
    assert!(!ran(("2", "3"), ("2", "3"), "f yx"));
    // x>0 looks at the real part only.
    assert!(ran(none, ("5", "-3"), "f 1/x"));
    assert!(!ran(none, ("-5", "3"), "f 1/x"));
    assert!(!ran(none, ("0", "3"), "f 1/x"));
}

/// Measured on an original HP-15C in FIX 4, starting outside complex mode (issue 12):
/// `f I` leaves LASTx alone.
#[test]
fn make_complex_leaves_last_x_alone() {
    let mut c = Calculator::new();
    assert_display(&mut c, "9 ENTER 1 +", "10.0000");
    assert_display(&mut c, "2 ENTER 3 f TAN", "2.0000");
    assert!(c.display().annunciators.complex);
    assert_display(&mut c, "g ENTER", "1.0000");
    assert_eq!(c.last_x().to_f64(), 1.0);
}

/// With complex mode already on, `f I` leaves LASTx and imaginary LASTx alone too, as on
/// an original HP-15C (issue 12; check 3b in `docs/measurements.md`, 2026-12-09).
#[test]
fn make_complex_leaves_imaginary_last_x_alone() {
    let mut c = Calculator::new();
    // (2 + 3i) + (4 + 5i): LASTx and imaginary LASTx take the old X, 4 + 5i.
    c.press_keys("2 ENTER 3 f TAN 4 ENTER 5 f TAN +").unwrap();
    let last_x = c.last_x();
    let imag_last_x = c.imaginary_stack().unwrap().last_x();
    assert_eq!((last_x.to_f64(), imag_last_x.to_f64()), (4.0, 5.0));
    c.press_keys("6 ENTER 7 f TAN").unwrap();
    assert_eq!(c.last_x(), last_x);
    assert_eq!(c.imaginary_stack().unwrap().last_x(), imag_last_x);
}
