//! Scientific, conversion, probability and statistics functions checked against the
//! HP-15C Owner's Handbook.

mod common;

use common::{Numbers, assert_display, assert_stack, reg, run_table};
use hp15c_core::{Calculator, Real};

/// `9.999999999E99` as the calculator clamps an overflow.
const MAX: f64 = 9.999999999e99;

/// The number `d.ddddddddd` with the given 10 digits (for example π as the calculator
/// holds it), written as digits so that clippy does not mistake it for a constant.
fn ten_digits(digits: u64) -> f64 {
    Real::from_scaled(digits, -9).to_f64()
}

#[test]
fn one_number_functions() {
    run_table(&[
        ("1 6 sqrt", "4.0000"),
        ("2 sqrt", "1.4142"),
        ("1 2 g sqrt", "144.0000"),
        ("1 5 CHS g sqrt", "225.0000"),
        ("1 ex", "2.7183"),
        ("1 0 g ex", "2.3026"),
        ("2 10x", "100.0000"),
        ("3 CHS 10x", "0.0010"),
        ("1 0 0 0 g 10x", "3.0000"),
        ("4 1/x", "0.2500"),
        ("3 1/x", "0.3333"),
        ("5 CHS g CHS", "5.0000"),
        ("5 g CHS", "5.0000"),
        ("3 . 7 g STO", "3.0000"),
        ("3 . 7 CHS g STO", "-3.0000"),
        ("3 . 7 f STO", "0.7000"),
        ("3 . 7 CHS f STO", "-0.7000"),
        ("0 . 5 CHS g STO", "0.0000"),
        ("2 g ex", "0.6931"),
    ]);
}

#[test]
fn trigonometry_in_each_angle_mode() {
    run_table(&[
        ("3 0 SIN", "0.5000"),
        ("6 0 COS", "0.5000"),
        ("4 5 TAN", "1.0000"),
        ("0 . 5 g SIN", "30.0000"),
        ("0 . 5 g COS", "60.0000"),
        ("1 g TAN", "45.0000"),
        ("g 8 1 SIN", "0.8415"),
        ("g 8 1 g SIN", "1.5708"),
        ("g 9 1 0 0 SIN", "1.0000"),
        ("g 9 1 g TAN", "50.0000"),
        // π SIN in RAD: π is held as 3.141592654, so the sine is not zero.
        ("g 8 g EEX SIN", "-4.1021  -10"),
    ]);
}

#[test]
fn hyperbolic_functions() {
    run_table(&[
        ("1 f GTO SIN", "1.1752"),
        ("1 f GTO COS", "1.5431"),
        ("1 f GTO TAN", "0.7616"),
        ("1 g GTO SIN", "0.8814"),
        ("2 g GTO COS", "1.3170"),
        ("0 . 5 g GTO TAN", "0.5493"),
        // HYP and HYP⁻¹ do not depend on the angle mode.
        ("g 8 1 f GTO SIN", "1.1752"),
    ]);
}

#[test]
fn hyp_is_cancelled_by_other_keys() {
    // The cancelling key is then handled as a fresh key.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER f GTO ENTER").unwrap();
    assert_stack(&calc, [5.0, 5.0, 5.0, 0.0]);
    calc.press_keys("g GTO 7").unwrap();
    assert_stack(&calc, [7.0, 5.0, 5.0, 0.0]);
    calc.press_keys("f GTO sqrt").unwrap();
    assert_eq!(calc.display().text, "2.6458");
    // A `g` after HYP starts its own prefix: g SIN is the arc sine.
    let mut calc = Calculator::new();
    calc.press_keys("0 . 5 f GTO g SIN").unwrap();
    assert_eq!(calc.display().text, "30.0000");
}

#[test]
fn factorial_and_gamma() {
    run_table(&[
        ("5 f 0", "120.0000"),
        ("0 f 0", "1.0000"),
        ("1 0 f 0", "3,628,800.000"),
        ("9 . 9 9 9 9 9 9 9 9 9 f 0", "3,628,799.991"),
        ("0 . 5 f 0", "0.8862"),
        ("1 . 5 f 0", "1.3293"),
        ("0 . 5 CHS f 0", "1.7725"),
        ("2 . 5 CHS f 0", "2.3633"),
    ]);
    let mut calc = Calculator::new();
    calc.press_keys("6 9 f 0").unwrap();
    assert_eq!(calc.mantissa_digits(), "1711224524");
    assert_eq!(calc.x().exponent(), 98);
    assert!(!calc.display().blinking);
}

#[test]
fn time_and_angle_conversions() {
    run_table(&[
        ("1 . 2 3 4 5 f 2", "1.1404"),
        ("1 . 1 4 0 4 2 g 2", "1.2345"),
        ("1 . 2 3 4 5 CHS f 2", "-1.1404"),
        ("1 . 1 4 0 4 2 CHS g 2", "-1.2345"),
        ("1 . 5 f 2", "1.3000"),
        ("1 8 0 f 3", "3.1416"),
        ("g EEX g 3", "180.0000"),
        ("9 0 f 3", "1.5708"),
    ]);
    let mut calc = Calculator::new();
    calc.press_keys("1 . 2 3 4 5 f 2").unwrap();
    assert_eq!(calc.mantissa_digits(), "1140420000");
    calc.press_keys("g 2").unwrap();
    assert_eq!(calc.mantissa_digits(), "1234500000");
    // 2.5 hours = 2 h 30 min.
    calc.press_keys("2 . 5 f 2").unwrap();
    assert_eq!(calc.x().to_f64(), 2.3);
}

#[test]
fn powers_and_counting() {
    run_table(&[
        ("2 ENTER 3 yx", "8.0000"),
        ("2 ENTER 3 CHS yx", "0.1250"),
        ("2 CHS ENTER 3 yx", "-8.0000"),
        ("2 CHS ENTER 2 yx", "4.0000"),
        ("9 ENTER 0 . 5 yx", "3.0000"),
        ("0 ENTER 2 yx", "0.0000"),
        ("2 ENTER 0 yx", "1.0000"),
        ("5 ENTER 3 f +", "60.0000"),
        ("5 ENTER 3 g +", "10.0000"),
        ("5 ENTER 0 f +", "1.0000"),
        ("5 ENTER 5 g +", "1.0000"),
        ("5 2 ENTER 5 g +", "2,598,960.000"),
    ]);
}

#[test]
fn percent_functions() {
    run_table(&[
        ("1 5 . 7 6 ENTER 6 g yx", "0.9456"),
        ("1 5 . 7 6 ENTER 6 g yx +", "16.7056"),
        ("1 5 . 7 6 ENTER 1 4 . 1 2 g 1/x", "-10.4061"),
        ("2 0 0 ENTER 5 g yx", "10.0000"),
        ("1 0 0 ENTER 1 1 0 g 1/x", "10.0000"),
    ]);
}

#[test]
fn percent_keeps_y_and_does_not_drop_the_stack() {
    let mut calc = Calculator::new();
    calc.press_keys("7 ENTER 2 0 0 ENTER 5 g yx").unwrap();
    assert_stack(&calc, [10.0, 200.0, 7.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 5.0);
    let mut calc = Calculator::new();
    calc.press_keys("7 ENTER 1 0 0 ENTER 1 1 0 g 1/x").unwrap();
    assert_stack(&calc, [10.0, 100.0, 7.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 110.0);
}

#[test]
fn percent_functions_do_not_overflow_early() {
    // 1E99 × 100 / 100 and 100 × (5E99 − 1000) / 1000 both fit.
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER 1 0 0 g yx").unwrap();
    assert!(!calc.display().blinking);
    assert_eq!(calc.x().to_f64(), 1e99);
    let mut calc = Calculator::new();
    calc.press_keys("1 0 0 0 ENTER 5 EEX 9 9 g 1/x").unwrap();
    assert!(!calc.display().blinking);
    assert_eq!(calc.x().to_f64(), 5e98);
}

#[test]
fn logs_and_trig_are_accurate_near_ill_conditioned_points() {
    let digits = |keys: &str| {
        let mut calc = Calculator::new();
        calc.press_keys(keys).unwrap();
        format!("{}E{}", calc.mantissa_digits(), calc.x().exponent())
    };
    assert_eq!(digits("1 . 0 0 0 0 0 0 0 0 1 g ex"), "9999999995E-10");
    assert_eq!(digits("1 . 0 0 0 0 0 0 0 0 1 g 10x"), "4342944817E-10");
    assert_eq!(digits("8 9 . 9 9 9 9 9 9 9 COS"), "1745329252E-9");
    assert_eq!(digits("1 7 9 . 9 9 9 9 9 9 9 SIN"), "1745329252E-9");
    assert_eq!(digits("g 8 1 ENTER 1 EEX 1 0 CHS - g COS"), "1414213562E-5");
    assert_eq!(digits("1 ENTER 1 EEX 1 0 CHS - g GTO TAN"), "1185949906E1");
}

#[test]
fn polar_and_rectangular_conversions() {
    // →P: y = 4 in Y, x = 3 in X gives r = 5 and θ = 53.13010235°.
    let mut calc = Calculator::new();
    calc.press_keys("7 ENTER 4 ENTER 3 g 1").unwrap();
    assert_stack(&calc, [5.0, 53.13010235, 7.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 3.0);
    // An r past the largest number is clamped and blinks: √2 × 9E99 at 45°.
    let mut calc = Calculator::new();
    calc.press_keys("9 EEX 9 9 ENTER g 1").unwrap();
    assert_eq!(calc.x().to_string(), "9.999999999E99");
    assert_eq!(calc.y().to_f64(), 45.0);
    assert!(calc.display().blinking);
    // →R: θ = 30° in Y, r = 2 in X gives x = 2 cos 30° and y = 2 sin 30° = 1.
    let mut calc = Calculator::new();
    calc.press_keys("7 ENTER 3 0 ENTER 2 f 1").unwrap();
    assert_stack(&calc, [1.732050808, 1.0, 7.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 2.0);
    // A right angle gives an exact zero.
    assert_display(&mut calc, "9 0 ENTER 1 f 1", "0.0000");
    assert_eq!(calc.y().to_f64(), 1.0);
    // The angle follows the angle mode.
    let mut calc = Calculator::new();
    calc.press_keys("g 9 1 ENTER 1 g 1").unwrap();
    assert_eq!(calc.x().to_f64(), ten_digits(1_414_213_562));
    assert_eq!(calc.y().to_f64(), 50.0);
    // →P then →R returns the original point.
    let mut calc = Calculator::new();
    calc.press_keys("4 ENTER 3 g 1 f 1").unwrap();
    assert_stack(&calc, [3.0, 4.0, 0.0, 0.0]);
}

#[test]
fn stack_effects_and_lastx() {
    // A one-number function enables lift and saves X in LASTx.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 4 sqrt 5").unwrap();
    assert_stack(&calc, [5.0, 2.0, 1.0, 0.0]);
    let mut calc = Calculator::new();
    calc.press_keys("9 sqrt g ENTER").unwrap();
    assert_stack(&calc, [9.0, 3.0, 0.0, 0.0]);
    let mut calc = Calculator::new();
    calc.press_keys("3 0 SIN g ENTER").unwrap();
    assert_stack(&calc, [30.0, 0.5, 0.0, 0.0]);
    // yx drops the stack and saves X.
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4 yx").unwrap();
    assert_stack(&calc, [81.0, 2.0, 1.0, 1.0]);
    assert_eq!(calc.last_x().to_f64(), 4.0);
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 2 ENTER 4 ENTER 3 f +").unwrap();
    assert_stack(&calc, [24.0, 2.0, 1.0, 1.0]);
    assert_eq!(calc.last_x().to_f64(), 3.0);
}

#[test]
fn constants_lift_like_recalled_numbers() {
    let mut calc = Calculator::new();
    calc.press_keys("5 g EEX").unwrap();
    assert_stack(&calc, [ten_digits(3_141_592_654), 5.0, 0.0, 0.0]);
    // After ENTER, lift is disabled: π replaces the copy in X.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER g EEX").unwrap();
    assert_stack(&calc, [ten_digits(3_141_592_654), 5.0, 0.0, 0.0]);
    let mut calc = Calculator::new();
    calc.press_keys("5 f ENTER").unwrap();
    assert_stack(&calc, [0.1017980433, 5.0, 0.0, 0.0]);
}

#[test]
fn error_zero_conditions() {
    let cases = [
        "4 CHS sqrt",
        "0 g ex",
        "4 CHS g ex",
        "0 g 10x",
        "2 CHS g 10x",
        "0 1/x",
        "0 ENTER 0 yx",
        "0 ENTER 2 CHS yx",
        "2 CHS ENTER 0 . 5 yx",
        "2 g SIN",
        "1 . 0 0 0 0 0 0 0 0 1 g COS",
        "2 CHS g COS",
        "0 . 5 g GTO COS",
        "2 g GTO TAN",
        "2 CHS g GTO TAN",
        "0 ENTER 5 g 1/x",
        "3 ENTER 5 f +",
        "3 ENTER 5 g +",
        "2 . 5 ENTER 1 f +",
        "5 ENTER 1 . 5 g +",
        "1 EEX 1 0 ENTER 2 f +",
        "1 EEX 1 0 ENTER 2 g +",
        "2 ENTER 1 EEX 1 0 f +",
        "5 CHS ENTER 2 f +",
        "5 ENTER 2 CHS g +",
    ];
    for keys in cases {
        let mut calc = Calculator::new();
        assert_display(&mut calc, keys, " Error  0");
    }
}

#[test]
fn error_leaves_stack_and_registers_unchanged() {
    let mut calc = Calculator::new();
    calc.press_keys("3 STO 4 7 ENTER 4 CHS sqrt").unwrap();
    assert_eq!(calc.display().text, " Error  0");
    // The next key only clears the error.
    calc.press_keys("BSP").unwrap();
    assert_stack(&calc, [-4.0, 7.0, 3.0, 0.0]);
    assert_eq!(reg(&calc, 4, false), 3.0);
    assert_eq!(calc.last_x().to_f64(), 0.0);
    let mut calc = Calculator::new();
    calc.press_keys("1 ENTER 0 ENTER 0 yx BSP").unwrap();
    assert_stack(&calc, [0.0, 0.0, 1.0, 0.0]);
}

#[test]
fn overflow_clamps_and_sets_flag_9() {
    for (keys, negative) in [
        ("3 0 0 ex", false),
        ("1 0 ENTER 1 0 0 yx", false),
        ("7 0 f 0", false),
        ("1 0 0 0 f 0", false),
        // The poles of x! and of TANH⁻¹, from the original firmware.
        ("3 CHS f 0", true),
        ("1 g GTO TAN", false),
        ("1 CHS g GTO TAN", true),
        ("9 0 TAN", false),
        ("2 7 0 TAN", false),
        // Hardware check 110: a positive overflow, not negative.
        ("9 0 CHS TAN", false),
        ("g 9 1 0 0 TAN", false),
        ("1 EEX 9 9 ENTER 1 EEX 9 9 *", false),
    ] {
        let mut calc = Calculator::new();
        calc.press_keys(keys).unwrap();
        assert!(calc.display().blinking, "{keys}");
        assert_eq!(calc.mantissa_digits(), "9999999999", "{keys}");
        assert_eq!(
            calc.x().to_f64(),
            if negative { -MAX } else { MAX },
            "{keys}"
        );
    }
    // Overflow is not an error: the clamped number is shown and the calculator goes on.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "9 0 TAN", "9.999999 99");
    assert!(calc.display().blinking);
    // `←` clears the blinking without changing X.
    assert_display(&mut calc, "BSP", "9.999999 99");
    assert!(!calc.display().blinking);
}

#[test]
fn underflow_gives_zero_and_then_reciprocal_is_error_zero() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 0 ENTER 1 0 0 CHS yx", "0.0000");
    assert!(!calc.display().blinking);
    assert_display(&mut calc, "1/x", " Error  0");
}

#[test]
fn rad_tangent_has_no_special_cases() {
    let mut calc = Calculator::new();
    calc.press_keys("g 8 g EEX 2 / TAN").unwrap();
    assert!(!calc.display().blinking);
    // π/2 is held as 1.570796327, a little above the true π/2: tan = -4.8756E9.
    assert_display(&mut calc, "", "-4,875,590,038.");
}

#[test]
fn degree_and_grad_trig_are_exact_at_quadrants() {
    run_table(&[
        ("1 8 0 SIN", "0.0000"),
        ("3 6 0 SIN", "0.0000"),
        ("7 2 0 SIN", "0.0000"),
        ("9 0 COS", "0.0000"),
        ("2 7 0 COS", "0.0000"),
        ("1 8 0 TAN", "0.0000"),
        ("0 SIN", "0.0000"),
        ("9 0 SIN", "1.0000"),
        ("2 7 0 SIN", "-1.0000"),
        ("1 8 0 COS", "-1.0000"),
        ("9 0 CHS SIN", "-1.0000"),
        ("1 8 0 CHS SIN", "0.0000"),
        ("g 9 2 0 0 SIN", "0.0000"),
        ("g 9 1 0 0 COS", "0.0000"),
        ("g 9 4 0 0 TAN", "0.0000"),
    ]);
    // The results are exact, not merely displayed as zero.
    for keys in ["1 8 0 SIN", "9 0 COS", "3 6 0 SIN", "7 2 0 0 SIN"] {
        let mut calc = Calculator::new();
        calc.press_keys(keys).unwrap();
        assert_eq!(calc.mantissa_digits(), "0000000000", "{keys}");
    }
    let mut calc = Calculator::new();
    calc.press_keys("3 0 SIN").unwrap();
    assert_eq!(calc.x().to_f64(), 0.5);
    calc.press_keys("6 0 COS").unwrap();
    assert_eq!(calc.x().to_f64(), 0.5);
    calc.press_keys("0 . 5 g SIN").unwrap();
    assert_eq!(calc.x().to_f64(), 30.0);
    // Reduction is exact for large and fractional angles: 3.6E12 = 360 × 10^10, and
    // 540.0000000 = 360 + 180.
    calc.press_keys("3 . 6 EEX 1 2 SIN").unwrap();
    assert_eq!(calc.mantissa_digits(), "0000000000");
    calc.press_keys("5 4 0 . 0 0 0 0 0 0 0 COS").unwrap();
    assert_eq!(calc.x().to_f64(), -1.0);
}

#[test]
fn rnd_rounds_to_the_displayed_digits() {
    let mut calc = Calculator::new();
    // FIX 2.
    assert_display(&mut calc, "f 7 2 1 . 2 3 4 5 g x<>y", "1.23");
    assert_eq!(calc.last_x().to_f64(), 1.2345);
    assert_display(&mut calc, "f 7 9", "1.230000000");
    assert_display(&mut calc, "f 7 0 2 . 5 g x<>y", "3.");
    assert_display(&mut calc, "2 . 5 CHS g x<>y", "-3.");
    // RND of 2/3 shown as 0.6667 makes 3 × RND(2/3) = 2.0001.
    assert_display(&mut calc, "f 7 4 2 ENTER 3 / g x<>y 3 *", "2.0001");
    // SCI 3: four significant digits.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "f 8 3 1 2 3 4 5 g x<>y", "1.235    04");
    assert_display(&mut calc, "f 7 4", "12,350.0000");
    assert_display(&mut calc, "f 8 0 1 2 3 g x<>y f 7 0", "100.");
    // ENG 2: three significant digits.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "f 9 2 1 2 3 4 5 g x<>y", "12.3     03");
    assert_display(&mut calc, "f 7 4", "12,300.0000");
    // A carry changes the exponent.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "f 8 2 9 . 9 9 9 g x<>y", "1.00     01");
    // Zero stays zero, and a number below the FIX range rounds as SCI.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "0 g x<>y", "0.0000");
    assert_display(&mut calc, "1 . 2 3 4 5 6 EEX 7 CHS g x<>y", "1.2346  -07");
    assert_eq!(calc.x().to_f64(), 1.2346e-7);
}

#[test]
fn random_number_sequence() {
    let mut calc = Calculator::new();
    // seed' = (1574352261 × seed + 1017980433) mod 10^10, starting from seed 0.
    assert_display(&mut calc, "f ENTER", "0.1018");
    assert_eq!(calc.x().to_f64(), 0.1017980433);
    assert_display(&mut calc, "f ENTER", "0.7365");
    assert_eq!(calc.x().to_f64(), 0.7365289446);
    assert_display(&mut calc, "f ENTER", "0.3248");
    assert_eq!(calc.x().to_f64(), 0.3247517839);
    // Each number lifts the stack.
    assert_stack(&calc, [0.3247517839, 0.7365289446, 0.1017980433, 0.0]);
}

#[test]
fn random_number_register() {
    // STO RAN# of 0.5 gives seed 5000000000, and
    // (1574352261 × 5000000000 + 1017980433) mod 10^10 = 6017980433.
    let mut calc = Calculator::new();
    calc.press_keys("0 . 5 STO ENTER").unwrap();
    assert_stack(&calc, [0.5, 0.0, 0.0, 0.0]);
    assert_display(&mut calc, "f ENTER", "0.6018");
    assert_eq!(calc.x().to_f64(), 0.6017980433);
    // The sign is ignored: -0.5 gives the same seed.
    let mut calc = Calculator::new();
    calc.press_keys("0 . 5 CHS STO f ENTER f ENTER").unwrap();
    assert_eq!(calc.x().to_f64(), 0.6017980433);
    // RCL RAN# recalls seed / 10^10 with a lift and does not advance the generator.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "RCL ENTER", "0.0000");
    calc.press_keys("f ENTER RCL f ENTER").unwrap();
    assert_stack(&calc, [0.1017980433, 0.1017980433, 0.0, 0.0]);
    calc.press_keys("RCL ENTER").unwrap();
    assert_stack(&calc, [0.1017980433, 0.1017980433, 0.1017980433, 0.0]);
    // A seed typed as 10 digits.
    let mut calc = Calculator::new();
    calc.press_keys("1 . 2 3 4 5 6 7 8 9 STO ENTER RCL ENTER")
        .unwrap();
    assert_eq!(calc.x().to_f64(), 0.1234567890);
}

#[test]
fn sto_and_rcl_f_show_the_f_annunciator() {
    let mut calc = Calculator::new();
    calc.press_keys("STO").unwrap();
    assert!(!calc.display().annunciators.f);
    calc.press_keys("f").unwrap();
    assert!(calc.display().annunciators.f);
    calc.press_keys("ENTER").unwrap();
    assert!(!calc.display().annunciators.f);
    calc.press_keys("RCL f").unwrap();
    assert!(calc.display().annunciators.f);
    calc.press_keys("TAN").unwrap();
    assert!(!calc.display().annunciators.f);
    // With an operator, only I is valid after f.
    calc.press_keys("STO + f").unwrap();
    assert!(calc.display().annunciators.f);
}

/// The data set of the statistics tests, entered as (y ENTER x Σ+):
///
/// | x | 1 | 2 | 3 | 4 | 5 |
/// |---|---|---|---|---|---|
/// | y | 2 | 4 | 5 | 4 | 5 |
///
/// Sums, computed by hand: n = 5, Σx = 15, Σx² = 55, Σy = 20, Σy² = 4 + 16 + 25 + 16 + 25 = 86,
/// Σxy = 2 + 8 + 15 + 16 + 25 = 66.
const DATA: &str = "2 ENTER 1 S+ 4 ENTER 2 S+ 5 ENTER 3 S+ 4 ENTER 4 S+ 5 ENTER 5 S+";

fn with_data() -> Calculator {
    let mut calc = Calculator::new();
    calc.press_keys(DATA).unwrap();
    calc
}

#[test]
fn sigma_plus_accumulates_in_registers() {
    let mut calc = Calculator::new();
    // Y = 2, X = 1: X shows n, Y is unchanged, LASTx holds the old X.
    assert_display(&mut calc, "2 ENTER 1 S+", "1.0000");
    assert_stack(&calc, [1.0, 2.0, 0.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 1.0);
    // Σ+ disables lift: the next number replaces n.
    calc.press_keys("7").unwrap();
    assert_stack(&calc, [7.0, 2.0, 0.0, 0.0]);

    let calc = with_data();
    assert_eq!(calc.display().text, "5.0000");
    let sums: Vec<f64> = (2..=7).map(|n| reg(&calc, n, false)).collect();
    assert_eq!(sums, [5.0, 15.0, 55.0, 20.0, 86.0, 66.0]);
    assert_stack(&calc, [5.0, 5.0, 4.0, 5.0]);
    assert_eq!(calc.last_x().to_f64(), 5.0);
}

#[test]
fn sigma_minus_removes_a_pair() {
    let mut calc = with_data();
    // Remove (x, y) = (5, 5): n = 4, Σx = 10, Σx² = 30, Σy = 15, Σy² = 61, Σxy = 41.
    assert_display(&mut calc, "5 ENTER 5 g S+", "4.0000");
    let sums: Vec<f64> = (2..=7).map(|n| reg(&calc, n, false)).collect();
    assert_eq!(sums, [4.0, 10.0, 30.0, 15.0, 61.0, 41.0]);
    assert_eq!(calc.y().to_f64(), 5.0);
    assert_display(&mut calc, "g 0", "2.5000");
    assert_eq!(calc.y().to_f64(), 3.75);
}

#[test]
fn mean_of_data_set() {
    // x̄ = 15 / 5 = 3 and ȳ = 20 / 5 = 4.
    let mut calc = with_data();
    assert_display(&mut calc, "g 0", "3.0000");
    // Lift was disabled by Σ+: ȳ replaces n, then x̄ lifts once.
    assert_stack(&calc, [3.0, 4.0, 5.0, 4.0]);
    // With lift enabled the stack lifts twice.
    let mut calc = with_data();
    calc.press_keys("RCL 3 g 0").unwrap();
    assert_stack(&calc, [3.0, 4.0, 15.0, 5.0]);
}

/// Owner's Handbook p. 50: `RCL Σ+` copies Σx (R3) into X and Σy (R5) into Y, lifting
/// the stack twice if lift is enabled, once if not, and enables lift. Its keycodes, `45 49`,
/// are inferred (no Handbook listing shows them); it takes one program byte.
#[test]
fn rcl_sigma_plus_copies_the_sums_into_x_and_y() {
    // Σ+ disables lift: Y and X replace n and the old Y; Z and T keep their values.
    let mut calc = with_data();
    assert_stack(&calc, [5.0, 5.0, 4.0, 5.0]);
    calc.press_keys("RCL S+").unwrap();
    assert_stack(&calc, [15.0, 20.0, 5.0, 4.0]);
    assert_eq!(calc.last_x().to_f64(), 5.0);
    // Lift is enabled afterwards, and with lift enabled the stack lifts twice.
    calc.press_keys("RCL S+").unwrap();
    assert_stack(&calc, [15.0, 20.0, 15.0, 20.0]);
    calc.press_keys("9").unwrap();
    assert_stack(&calc, [9.0, 15.0, 20.0, 15.0]);
    // The sums are unchanged.
    let sums: Vec<f64> = (2..=7).map(|n| reg(&calc, n, false)).collect();
    assert_eq!(sums, [5.0, 15.0, 55.0, 20.0, 86.0, 66.0]);
}

#[test]
fn rcl_sigma_plus_in_a_program() {
    let mut calc = with_data();
    common::key_in_program(&mut calc, &[("RCL S+", "45 49")]);
    assert_eq!(calc.program_lines().len(), 1);
    calc.press_keys("R/S").unwrap();
    common::run_to_stop(&mut calc);
    assert_stack(&calc, [15.0, 20.0, 5.0, 4.0]);
}

#[test]
fn rcl_sigma_plus_fails_when_the_statistics_registers_are_not_allocated() {
    // Only R0 to R6 exist: like x̄ and Σ+, RCL Σ+ needs R2 to R7.
    let mut calc = Calculator::new();
    calc.press_keys("6 f SIN COS").unwrap();
    assert_display(&mut calc, "RCL S+", " Error  3");
    let mut calc = Calculator::new();
    calc.press_keys("6 f SIN COS").unwrap();
    assert_display(&mut calc, "g 0", " Error  3");
}

#[test]
fn standard_deviation_of_data_set() {
    // sx = √((5·55 − 15²) / (5·4)) = √2.5 = 1.58113883.
    // sy = √((5·86 − 20²) / (5·4)) = √1.5 = 1.224744871.
    let mut calc = with_data();
    assert_display(&mut calc, "g .", "1.5811");
    assert_eq!(calc.x().to_f64(), 1.58113883);
    assert_eq!(calc.y().to_f64(), 1.224744871);
    assert_display(&mut calc, "x<>y", "1.2247");
    let mut calc = with_data();
    calc.press_keys("RCL 3 g .").unwrap();
    assert_eq!(calc.z().to_f64(), 15.0);
}

#[test]
fn linear_regression_of_data_set() {
    // slope = (5·66 − 15·20) / (5·55 − 15²) = 30 / 50 = 0.6,
    // intercept = (20 − 0.6·15) / 5 = 2.2.
    let mut calc = with_data();
    assert_display(&mut calc, "f S+", "2.2000");
    assert_eq!(calc.y().to_f64(), 0.6);
    assert_stack(&calc, [2.2, 0.6, 5.0, 4.0]);
}

#[test]
fn estimate_and_correlation_of_data_set() {
    // ŷ(6) = 2.2 + 0.6·6 = 5.8, and r = 30 / √(50 · 30) = 0.7745966692.
    let mut calc = with_data();
    assert_display(&mut calc, "6 f .", "5.8000");
    assert_eq!(calc.y().to_f64(), 0.7745966692);
    // The stack lifts once for r; LASTx holds x.
    assert_stack(&calc, [5.8, 0.7745966692, 5.0, 4.0]);
    assert_eq!(calc.last_x().to_f64(), 6.0);
    // ŷ at x̄ is ȳ.
    assert_display(&mut calc, "3 f .", "4.0000");
    // After removing the pair (5, 5), the fit changes: n = 4, Σx = 10, Σx² = 30, Σy = 15,
    // Σxy = 41, so slope = (4·41 − 10·15) / (4·30 − 10²) = 14 / 20 = 0.7 and
    // intercept = (15 − 0.7·10) / 4 = 2, which is also ŷ(0).
    let mut calc = with_data();
    calc.press_keys("5 ENTER 5 g S+ 0 f .").unwrap();
    assert_eq!(calc.x().to_f64(), 2.0);
}

#[test]
fn clear_sigma_zeroes_registers_and_stack() {
    let mut calc = Calculator::new();
    calc.press_keys("9 STO 1 8 STO 8").unwrap();
    calc.press_keys(DATA).unwrap();
    calc.press_keys("f GSB").unwrap();
    for n in 2..=7 {
        assert_eq!(reg(&calc, n, false), 0.0, "R{n}");
    }
    assert_stack(&calc, [0.0, 0.0, 0.0, 0.0]);
    // LASTx and the other registers are untouched.
    assert_eq!(calc.last_x().to_f64(), 5.0);
    assert_eq!(reg(&calc, 1, false), 9.0);
    assert_eq!(reg(&calc, 8, false), 8.0);
    // The statistics start over.
    assert_display(&mut calc, "g 0", " Error  2");
}

#[test]
fn statistics_error_two_cases() {
    let cases = [
        // n = 0.
        "g 0",
        "g .",
        "f S+",
        "6 f .",
        // n = 1.
        "2 ENTER 3 S+ g .",
        "2 ENTER 3 S+ f S+",
        "2 ENTER 3 S+ 6 f .",
        // All x equal: the line is undefined.
        "2 ENTER 1 S+ 3 ENTER 1 S+ f S+",
        "2 ENTER 1 S+ 3 ENTER 1 S+ 6 f .",
        // All y equal: r is undefined.
        "3 ENTER 1 S+ 3 ENTER 2 S+ 5 f .",
        // Σ− back to n = 0.
        "2 ENTER 1 S+ 2 ENTER 1 g S+ g 0",
    ];
    for keys in cases {
        let mut calc = Calculator::new();
        assert_display(&mut calc, keys, " Error  2");
    }
    // The failed function changes nothing.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 3 S+ 7 g .").unwrap();
    assert_eq!(calc.display().text, " Error  2");
    calc.press_keys("BSP").unwrap();
    assert_stack(&calc, [7.0, 2.0, 0.0, 0.0]);
    assert_eq!(calc.last_x().to_f64(), 3.0);
    assert_eq!(reg(&calc, 2, false), 1.0);
}

#[test]
fn statistics_edge_cases_that_are_not_errors() {
    // Equal x gives sx = 0 and a defined sy.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 1 S+ 3 ENTER 1 S+ g .").unwrap();
    assert_eq!(calc.x().to_f64(), 0.0);
    assert_eq!(calc.y().to_f64(), ten_digits(7_071_067_812) / 10.0);
    // Equal y gives a flat line: intercept 3, slope 0.
    let mut calc = Calculator::new();
    calc.press_keys("3 ENTER 1 S+ 3 ENTER 2 S+ f S+").unwrap();
    assert_eq!(calc.x().to_f64(), 3.0);
    assert_eq!(calc.y().to_f64(), 0.0);
}

#[test]
fn statistics_overflow_clamps_and_sets_flag_9() {
    let mut calc = Calculator::new();
    calc.press_keys("1 EEX 9 9 ENTER 1 EEX 9 9 S+").unwrap();
    assert!(calc.display().blinking);
    assert_eq!(reg(&calc, 4, false), MAX);
    assert_eq!(reg(&calc, 7, false), MAX);
    assert_eq!(reg(&calc, 3, false), 1e99);
    assert_eq!(calc.x().to_f64(), 1.0);
}

#[test]
fn registers_r2_to_r7_are_ordinary_registers() {
    // Σ+ adds into whatever the registers hold.
    let mut calc = Calculator::new();
    calc.press_keys("1 0 STO 2 2 ENTER 1 S+").unwrap();
    assert_eq!(reg(&calc, 2, false), 11.0);
    assert_eq!(calc.x().to_f64(), 11.0);
}

#[test]
fn stack_lift_effects_follow_appendix_b() {
    // STO enables lift, so 7 lifts over the copy of 2 that ENTER left in X.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER STO 1 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 2.0));
    assert_eq!(calc.z().to_f64(), 2.0);

    // CLEAR REG (f x<>y) is neutral: lift stays disabled after ENTER ...
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER f x<>y 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 2.0));
    assert_eq!(calc.z().to_f64(), 0.0);
    // ... and stays enabled after an arithmetic result.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 3 + f x<>y 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 5.0));

    // FIX 2 is neutral in the same way.
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER f 7 2 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 2.0));
    assert_eq!(calc.z().to_f64(), 0.0);
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 3 + f 7 2 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 5.0));

    // Deleting the only digit with <- disables lift: 7 replaces the cleared X.
    let mut calc = Calculator::new();
    calc.press_keys("5 BSP 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (7.0, 0.0));

    // CHS during entry is neutral and entry continues.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 6 CHS 7").unwrap();
    assert_eq!((calc.x().to_f64(), calc.y().to_f64()), (-67.0, 5.0));
}

/// Owner's Handbook pp. 48-49: seed 0.5764, then RAN# gives 0.3422 and 0.2809, and
/// `RCL RAN#` gives 0.2809. This also checks the generator constants.
#[test]
fn random_number_handbook_example() {
    let mut calc = Calculator::new();
    calc.press_keys(". 5 7 6 4 STO ENTER").unwrap();
    assert_display(&mut calc, "f ENTER", "0.3422");
    assert_display(&mut calc, "f ENTER", "0.2809");
    assert_display(&mut calc, "RCL ENTER", "0.2809");
}

/// Hardware check 106: a seed below 0.1 comes back unchanged.
#[test]
fn sto_random_keeps_a_seed_below_one_tenth() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, ". 0 5 STO ENTER RCL ENTER", "0.0500");
    assert_eq!(calc.x().to_f64(), 0.05);
    assert_display(&mut calc, ". 5 STO ENTER RCL ENTER", "0.5000");
    // 0.0123456789 keeps all ten decimals (the case of hardware check 112 stored as a
    // seed).
    let mut calc = Calculator::new();
    calc.press_keys("1 . 2 3 4 5 6 7 8 9 1 EEX CHS 2 STO ENTER RCL ENTER")
        .unwrap();
    assert_eq!(calc.x().to_f64(), 0.0123456789);
}

/// Hardware checks 7 and 111: a rounding carry past E99 is not rounded. The display shows
/// the first seven mantissa digits, cut, and RND changes nothing. SCI and ENG apply the
/// same rule.
#[test]
fn rounding_carry_past_e99_is_not_rounded() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "1 EEX 9 9 ENTER 1 0 *", "9.999999 99");
    assert!(calc.display().blinking);
    let mut calc = Calculator::new();
    assert_display(&mut calc, "9 . 9 9 9 9 6 EEX 9 9", "9.99996  99");
    assert!(!calc.display().blinking);
    assert_display(&mut calc, "g x<>y", "9.999960 99");
    assert_display(&mut calc, "ENTER", "9.999960 99");
    assert!(!calc.display().blinking);
    assert_eq!(calc.mantissa_digits(), "9999960000");
    // In FIX 9 the overflow already showed `9.999999 99`.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "f 7 9 1 EEX 9 9 ENTER 1 0 *", "9.999999 99");
    assert!(calc.display().blinking);
    // Hardware check 7: SCI 2 and ENG 2.
    let mut calc = Calculator::new();
    assert_display(
        &mut calc,
        "f 8 2 9 . 9 9 9 9 6 EEX 9 9 ENTER",
        "9.999960 99",
    );
    assert_display(&mut calc, "f 9 2", "9.999960 99");
}

/// Hardware check 109, in FIX 9: →H.MS rounds to 10 digits after each of two passes.
#[test]
fn to_hms_matches_the_hardware() {
    for (keys, expected) in [
        ("f 7 9 1 . 9 9 9 9 9 9 9 9 9 f 2", "1.595999999"),
        ("f 7 9 1 . 0 0 0 0 0 0 0 0 1 f 2", "1.000000001"),
        ("f 7 9 1 . 0 0 0 0 0 0 0 0 2 f 2", "1.000000001"),
        ("f 7 9 1 . 0 0 0 0 0 0 0 0 7 f 2", "1.000000002"),
        ("f 7 9 7 . 2 5 0 0 0 0 0 1 8 f 2", "7.150000007"),
    ] {
        let mut calc = Calculator::new();
        assert_display(&mut calc, keys, expected);
    }
}

/// Hardware check 106, in FIX 9: `STO RAN#` then `RCL RAN#`. Below 1 the seed is the
/// first ten decimals of |X|, cut and not rounded; from 1 up it is the mantissa digits as
/// a fraction, with the exponent ignored; the sign is dropped.
#[test]
fn sto_random_seed_rule_matches_the_hardware() {
    for (keys, text, digits) in [
        (". 0 5", "0.050000000", "5000000000"),
        ("1 2 . 5", "0.125000000", "1250000000"),
        ("7", "0.700000000", "7000000000"),
        ("3 . 5", "0.350000000", "3500000000"),
        ("5 0", "0.500000000", "5000000000"),
        ("5 0 0", "0.500000000", "5000000000"),
        ("5 0 0 0", "0.500000000", "5000000000"),
        ("5 EEX 2 0", "0.500000000", "5000000000"),
        (". 2 5 CHS", "0.250000000", "2500000000"),
        // 1.234567891E-2 and 1.234567896E-2 give the same seed: the extra digit is cut.
        (
            "1 . 2 3 4 5 6 7 8 9 1 EEX CHS 2",
            "0.012345679",
            "1234567890",
        ),
        (
            "1 . 2 3 4 5 6 7 8 9 6 EEX CHS 2",
            "0.012345679",
            "1234567890",
        ),
    ] {
        let mut calc = Calculator::new();
        calc.press_keys("f 7 9").unwrap();
        let all = format!("{keys} STO ENTER RCL ENTER");
        assert_display(&mut calc, &all, text);
        assert_eq!(calc.mantissa_digits(), digits, "{keys}");
    }
}

/// Hardware check 106, in FIX 9: the ten digits of the first three numbers after seed
/// .5764, beyond the four digits the Handbook shows.
#[test]
fn random_number_generator_digits_match_the_hardware() {
    let mut calc = Calculator::new();
    calc.press_keys("f 7 9 . 5 7 6 4 STO ENTER").unwrap();
    for digits in ["3421980433", "2809289446", "2131517839"] {
        calc.press_keys("f ENTER").unwrap();
        assert_eq!(calc.mantissa_digits(), digits);
    }
}
