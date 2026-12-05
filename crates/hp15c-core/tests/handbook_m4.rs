//! Complex mode and the imaginary stack checked against Section 11 of the HP-15C Owner's
//! Handbook ("Calculating With Complex Numbers"). Page numbers are the printed ones.
//!
//! The Handbook writes the real stack on the left and the imaginary stack on the right.
//! Here `re` and `im` hold `[x, y, z, t]` of each. Complex arithmetic is not implemented
//! yet, so the examples stop before the first function that needs it.

mod common;

use common::{assert_display, assert_stack, key_in_program, run_to_stop};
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
    assert_display(&mut c, "2", "2.");
    assert_stack(&c, [2.0, 6.0, 7.0, 8.0]);
    assert_display(&mut c, "ENTER", "2.0000");
    assert_stack(&c, [2.0, 2.0, 6.0, 7.0]);
    assert_display(&mut c, "3", "3.");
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
    step(
        &mut c,
        "4",
        "4.",
        [4.0, 2.0, 6.0, 7.0],
        [0.0, 3.0, 0.0, 0.0],
    );
    step(
        &mut c,
        "ENTER",
        "4.0000",
        [4.0, 4.0, 2.0, 6.0],
        [0.0, 0.0, 3.0, 0.0],
    );
    step(
        &mut c,
        "5",
        "5.",
        [5.0, 4.0, 2.0, 6.0],
        [0.0, 0.0, 3.0, 0.0],
    );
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
    step(
        &mut c,
        "7",
        "7.",
        [7.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );

    // CLx (g ←) does the same.
    let mut c = six_plus_eight_i();
    step(
        &mut c,
        "g BSP",
        "0.0000",
        [0.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );
    step(
        &mut c,
        "7",
        "7.",
        [7.0, 6.0, 3.0, 3.0],
        [8.0, 0.0, 4.0, 4.0],
    );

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
        "5.",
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
    step(
        &mut c,
        "7",
        "7.",
        [7.0, 4.0, 0.0, 0.0],
        [0.0, 5.0, 0.0, 0.0],
    );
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
    step(
        &mut c,
        "8",
        "8.",
        [8.0, 0.0, 0.0, 0.0],
        [7.0, 0.0, 0.0, 0.0],
    );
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
    step(
        &mut c,
        "9",
        "9.",
        [9.0, 0.0, 0.0, 0.0],
        [8.0, 0.0, 0.0, 0.0],
    );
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
        "4.",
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
        "10.",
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

/// A function that sets LASTx saves both parts of X, and LSTx recalls both (p. 131). The
/// function itself still works on the real part only in this step.
#[test]
fn last_x_holds_both_parts() {
    let mut c = Calculator::new();
    c.press_keys("9 ENTER 5 f TAN").unwrap();
    assert_stacks(&c, [9.0, 0.0, 0.0, 0.0], [5.0, 0.0, 0.0, 0.0]);
    // √x acts on the real part: 3 + 5i, and LASTx is 9 + 5i.
    step(
        &mut c,
        "sqrt",
        "3.0000",
        [3.0, 0.0, 0.0, 0.0],
        [5.0, 0.0, 0.0, 0.0],
    );
    assert_eq!(c.last_x().to_f64(), 9.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 5.0);
    // Recalling LASTx lifts both stacks and recalls both parts.
    step(
        &mut c,
        "g ENTER",
        "9.0000",
        [9.0, 3.0, 0.0, 0.0],
        [5.0, 5.0, 0.0, 0.0],
    );
}

/// A two-number function drops both stacks, leaving imaginary X as the old imaginary Y
/// until step 2 gives it the complex result.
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
        [2.0, 0.0, 0.0, 0.0],
    );
    assert_eq!(c.last_x().to_f64(), 3.0);
    assert_eq!(c.imaginary_stack().unwrap().last_x().to_f64(), 4.0);
}

/// CLEAR Σ zeroes both stacks in complex mode.
#[test]
fn clear_sigma_zeroes_both_stacks() {
    let mut c = six_plus_eight_i();
    step(
        &mut c,
        "f GSB",
        "0.0000",
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
    );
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
        assert_display(&mut c, keys, "Error 10");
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
    assert_display(&mut c, "g RCL", "60 5 0-0");
    c.press_keys("f -").unwrap();
    assert!(c.is_complex_mode());
    assert_display(&mut c, "g RCL", "60 0 0-0");

    // A function that is already in complex mode may not grow data past the pool.
    assert_display(&mut c, "6 1 f SIN COS", "Error 10");
    c.press_keys("ENTER").unwrap();
    assert_eq!(c.highest_register(), 60);
}

/// MEM shows the 5 registers of the complex stack as taken.
#[test]
fn mem_counts_the_complex_stack() {
    let mut c = Calculator::new();
    assert_display(&mut c, "g RCL", "19 46 0-0");
    c.press_keys("f -").unwrap();
    assert_display(&mut c, "g RCL", "19 41 0-0");
    c.press_keys("g 5 8").unwrap();
    assert_display(&mut c, "g RCL", "19 46 0-0");
}

/// Program memory and the complex stack share the pool, in both directions.
#[test]
fn program_memory_and_complex_stack_share_the_pool() {
    // dd = 60 and complex mode use the whole pool, so a program line is Error 4.
    let mut c = Calculator::new();
    c.press_keys("6 0 f SIN COS f -").unwrap();
    assert_display(&mut c, "g R/S", "000-");
    assert_display(&mut c, "1", "Error 4");
    // The next key only clears the error.
    c.press_keys("ON g R/S").unwrap();
    assert!(!c.is_program_mode());
    assert!(c.program_lines().is_empty());

    // Without complex mode the same line fits, and then complex mode does not.
    let mut c = Calculator::new();
    c.press_keys("6 0 f SIN COS g R/S 1 g R/S").unwrap();
    assert_eq!(c.program_lines().len(), 1);
    assert_display(&mut c, "f -", "Error 10");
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
    assert_display(&mut c, "7", "7.");
    // (i) ends digit entry and shows imaginary X, which the new number zeroed.
    assert_display(&mut c, "f COS", "0.00");
    // The next digit starts a new number rather than extending 7, and lift is enabled.
    assert_display(&mut c, "5", "5.");
    assert_eq!(c.y().to_f64(), 7.0);
    // (i) leaves stack lift alone: after ENTER the next number overwrites X.
    c.press_keys("ENTER f COS").unwrap();
    assert_display(&mut c, "6", "6.");
    assert_eq!(c.y().to_f64(), 5.0);
}

/// `(i)` is Error 3 outside complex mode and does nothing in program mode.
#[test]
fn show_imaginary_outside_complex_mode() {
    let mut c = Calculator::new();
    c.press_keys("5 ENTER").unwrap();
    assert_display(&mut c, "f COS", "Error 3");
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
    assert_eq!(c.memory_status().to_string(), "19 45 1-3");

    c.press_keys("2 ENTER 3 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "3.0000");
    assert!(c.is_complex_mode());
    assert_stacks(&c, [3.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0]);
    assert_eq!(c.memory_status().to_string(), "19 40 1-3");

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
    assert_eq!(c.display().text, "Error 10");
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
