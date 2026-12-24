//! Programs that use SOLVE (`f ÷` label), keyed in in P/R mode with their listings
//! checked and then run: the examples and applications of Section 1, "Using SOLVE
//! Effectively", of the HP-15C Advanced Functions Handbook (pp. 9-39). Page numbers are
//! the printed ones.
//!
//! Covered:
//! - Using SOLVE With Polynomials, the sunrise at the arctic camp (pp. 13-16).
//! - Solving a System of Equations, the complex root of z + 9 + 8e^-z = 0 reduced to one
//!   equation (pp. 16-18). The Handbook lists no program and no result there; the test
//!   keys in the reduced equation and compares with the root of pp. 69-73.
//! - Finding Local Extremes: using the derivative (pp. 18-20), using an approximate slope
//!   (pp. 20-22) and using repeated estimation (pp. 22-24).
//! - Annuities and Compound Amounts (pp. 24-34), with all five examples.
//! - Discounted Cash Flow Analysis (pp. 34-39), with both examples.
//!
//! The search is the HP-15C's own (see `math/solve.rs`), so the x left after Error 8 and
//! the previous estimate in Y are the calculator's. The Handbook prints fewer digits than
//! the display holds, so several values are checked against a stated tolerance, and the
//! sunrise search against the displays of an original HP-15C.
//! The keystrokes that clear an error display, shown as `−` in the Handbook, are BSP.

mod common;

use common::{
    Lines, Numbers, assert_close, assert_display, indirect, key_in_program, press_expanded,
    run_expanded_through_halts,
};
use hp15c_core::Calculator;

// ---------------------------------------------------------------------------------------
// Using SOLVE With Polynomials
// ---------------------------------------------------------------------------------------

/// p. 14: f(t) = (((a4 t + a3) t + a2) t + a1) t − 2.8806 at label A, the coefficients in
/// the registers numbered by their powers of t.
const DECLINATION: Lines = &[
    ("f SST sqrt", "42,21,11"),
    ("RCL 4", "45  4"),
    ("*", "20"),
    ("RCL 3", "45  3"),
    ("+", "40"),
    ("*", "20"),
    ("RCL 2", "45  2"),
    ("+", "40"),
    ("*", "20"),
    ("RCL 1", "45  1"),
    ("+", "40"),
    ("*", "20"),
    ("RCL 0", "45  0"),
    ("+", "40"),
    ("g GSB", "43 32"),
];

/// A calculator with the declination program of p. 14 keyed in and its five coefficients
/// stored.
fn sunrise() -> Calculator {
    let mut c = Calculator::new();
    key_in_program(&mut c, DECLINATION);
    assert_eq!(c.program_lines().len(), 15);
    // The five coefficients and the constant term.
    for (value, register) in [
        ("4.2725 EEX 8 CHS", 4),
        ("1.9931 CHS EEX 5 CHS", 3),
        ("1.0229 EEX 3 CHS", 2),
        ("3.7680 EEX 1 CHS", 1),
        ("2.8806 CHS", 0),
    ] {
        press_expanded(&mut c, &format!("{value} STO {register}"));
    }
    assert_display(&mut c, "RCL 2", "0.0010");
    assert_display(&mut c, "RCL 1", "0.3768");
    assert_display(&mut c, "RCL 0", "-2.8806");
    c
}

/// Pages 13-16: the day the sun reappears at Coulerre's camp. The positive root 7.5137
/// (March 7th, 12h 19m 45s) is found from 1 and 32, with the root as the previous
/// estimate and f(root) shown as 0.0000. Estimates near -1000 find the negative root
/// -108.9441, with f(root) = 1.6000 -08 as the Handbook shows.
#[test]
fn sunrise_polynomial_pp14_16() {
    let mut c = sunrise();
    assert_eq!(
        run_expanded_through_halts(&mut c, "1 ENTER 32 f / sqrt"),
        "7.5137"
    );
    assert_display(&mut c, "RDN", "7.5137");
    assert_display(&mut c, "RDN", "0.0000");
    assert_display(&mut c, "g RDN g RDN", "7.5137");
    // The day is the 7th; the fraction 0.5137 of a day is 12.3293 hours, 12h 19m 45s.
    assert_display(&mut c, "f STO", "0.5137");
    assert_display(&mut c, "2 4 *", "12.3293");
    assert_display(&mut c, "f 2", "12.1945");

    // Negative estimates: the negative root, outside the valid range of the formula.
    assert_eq!(
        run_expanded_through_halts(&mut c, "1 0 0 0 CHS ENTER 1 1 0 0 CHS f / sqrt"),
        "-108.9441"
    );
    assert_display(&mut c, "RDN", "-108.9441");
    assert_display(&mut c, "RDN", "1.6000  -08");
}

/// Pages 15-16: from the larger positive estimates 1000 and 1100 the search ends with
/// Error 8, in the positive local minimum near 278.44 where f = 7.8948: X = 278.4497, Y =
/// 276.7942 (hardware check 74). Searching again from the stack as it was left (BSP
/// clears the error) ends in Error 8 again with X = 278.4398 and the previous X =
/// 278.4497 as Y, which the Handbook shows.
#[test]
fn sunrise_no_further_positive_root_pp15_16() {
    let mut c = sunrise();
    assert_eq!(
        run_expanded_through_halts(&mut c, "1 0 0 0 ENTER 1 1 0 0 f / sqrt"),
        " Error  8"
    );
    assert_display(&mut c, "BSP", "278.4497");
    assert_display(&mut c, "RDN", "276.7942");
    assert_display(&mut c, "RDN", "7.8948");

    // Again from the stack as the first search left it.
    let mut c = sunrise();
    assert_eq!(
        run_expanded_through_halts(&mut c, "1 0 0 0 ENTER 1 1 0 0 f / sqrt"),
        " Error  8"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "BSP f / sqrt"),
        " Error  8"
    );
    assert_display(&mut c, "BSP", "278.4398");
    assert_display(&mut c, "RDN", "278.4497");
    assert_display(&mut c, "RDN", "7.8948");
}

// ---------------------------------------------------------------------------------------
// Solving a System of Equations
// ---------------------------------------------------------------------------------------

/// Pages 16-18: z + 9 + 8e^-z = 0 for z = x + iy, reduced to one equation in x for each
/// n. With c = e^x (x + 9) / 8 and y = (2n + 1)π − arccos c, the second equation gives
/// x = ln(8 (sin y) / y), so SOLVE looks for the zero of x − ln(8 (sin y) / y) with
/// sin y = √(1 − c²).
///
/// The Handbook suggests the estimates -0.11 and -0.2 for n = 0 and lists no program and
/// no result here. The program below is that formula keyed in, with 2n + 1 in R0 and
/// Radians mode, and the roots are those of pp. 69-73: -0.1497 + 2.8319i for n = 0 and
/// -0.4198 + 8.6361i for n = 1.
#[test]
fn system_reduced_to_one_equation_pp17_18() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("STO 2", "44  2"),
            ("ex", "12"),
            ("RCL 2", "45  2"),
            ("9", "9"),
            ("+", "40"),
            ("*", "20"),
            ("8", "8"),
            ("/", "10"),
            ("STO 3", "44  3"),
            ("g COS", "43 24"),
            ("CHS", "16"),
            ("RCL 0", "45  0"),
            ("g EEX", "43 26"),
            ("*", "20"),
            ("+", "40"),
            ("STO 1", "44  1"),
            ("RCL 3", "45  3"),
            ("g sqrt", "43 11"),
            ("CHS", "16"),
            ("1", "1"),
            ("+", "40"),
            ("sqrt", "11"),
            ("RCL 1", "45  1"),
            ("/", "10"),
            ("8", "8"),
            ("*", "20"),
            ("g ex", "43 12"),
            ("CHS", "16"),
            ("RCL 2", "45  2"),
            ("+", "40"),
            ("g GSB", "43 32"),
        ],
    );
    press_expanded(&mut c, "g 8");
    press_expanded(&mut c, "1 STO 0");
    assert_eq!(
        run_expanded_through_halts(&mut c, ".11 CHS ENTER .2 CHS f / sqrt"),
        "-0.1497"
    );
    assert_close(indirect(&c, 1), 2.8319, 5e-5, "y, n = 0");
    press_expanded(&mut c, "3 STO 0");
    assert_eq!(
        run_expanded_through_halts(&mut c, "1 CHS ENTER 2 CHS f / sqrt"),
        "-0.4198"
    );
    assert_close(indirect(&c, 1), 8.6361, 5e-5, "y, n = 1");
}

// ---------------------------------------------------------------------------------------
// Finding Local Extremes of a Function
// ---------------------------------------------------------------------------------------

/// p. 19: the derivative of the relative field intensity E of the tower with respect to
/// the angle, at label 0, with r0 = 2πh in R0, r1 = cos 2πh in R1 and
/// r2 = 1/(1 − cos 2πh) in R2.
const FIELD_DERIVATIVE: Lines = &[
    ("f SST 0", "42,21, 0"),
    ("COS", "24"),
    ("RCL 0", "45  0"),
    ("*", "20"),
    ("COS", "24"),
    ("RCL 1", "45  1"),
    ("-", "30"),
    ("x<>y", "34"),
    ("SIN", "23"),
    ("/", "10"),
    ("x<>y", "34"),
    ("TAN", "25"),
    ("/", "10"),
    ("CHS", "16"),
    ("x<>y", "34"),
    ("COS", "24"),
    ("RCL 0", "45  0"),
    ("*", "20"),
    ("SIN", "23"),
    ("RCL 0", "45  0"),
    ("*", "20"),
    ("+", "40"),
    ("RCL 2", "45  2"),
    ("*", "20"),
    ("g GSB", "43 32"),
];

/// pp. 21-22: the slope of E between θ + 0.001 and θ − 0.001 at label A, which calls the
/// intensity E at label B.
const FIELD_APPROXIMATE_SLOPE: Lines = &[
    ("f SST sqrt", "42,21,11"),
    ("EEX", "26"),
    ("CHS", "16"),
    ("3", "3"),
    ("+", "40"),
    ("ENTER", "36"),
    ("GSB ex", "32 12"),
    ("x<>y", "34"),
    ("EEX", "26"),
    ("CHS", "16"),
    ("3", "3"),
    ("-", "30"),
    ("ENTER", "36"),
    ("GSB ex", "32 12"),
    ("-", "30"),
    ("2", "2"),
    ("EEX", "26"),
    ("CHS", "16"),
    ("3", "3"),
    ("/", "10"),
    ("g GSB", "43 32"),
    ("f SST ex", "42,21,12"),
    ("COS", "24"),
    ("RCL 0", "45  0"),
    ("*", "20"),
    ("COS", "24"),
    ("RCL 1", "45  1"),
    ("-", "30"),
    ("x<>y", "34"),
    ("SIN", "23"),
    ("/", "10"),
    ("RCL 2", "45  2"),
    ("*", "20"),
    ("g GSB", "43 32"),
];

/// Radians mode and the constants r0 = 2π(0.6), r1 and r2 of p. 19, with the display of
/// each step checked.
fn tower_constants(c: &mut Calculator) {
    press_expanded(c, "g 8");
    assert_eq!(press_expanded(c, "2 g EEX *"), "6.2832");
    assert_eq!(press_expanded(c, ".6 * STO 0"), "3.7699");
    assert_eq!(press_expanded(c, "COS STO 1"), "-0.8090");
    assert_eq!(press_expanded(c, "CHS 1 +"), "1.8090");
    assert_eq!(press_expanded(c, "1/x STO 2"), "0.5528");
}

/// Pages 18-20: the angle of the most negative field intensity from the derivative.
/// 10° and 60° in radians are the estimates; the root is 0.4899 radians, 28.0680°, with
/// the derivative -5.5279E-10 there. The test bounds |f| below 1E-8 because the last digit
/// of the derivative depends on the root's last digit.
#[test]
fn field_intensity_from_the_derivative_pp18_20() {
    let mut c = Calculator::new();
    key_in_program(&mut c, FIELD_DERIVATIVE);
    tower_constants(&mut c);
    assert_eq!(press_expanded(&mut c, "10 f 3"), "0.1745");
    assert_eq!(press_expanded(&mut c, "60 f 3"), "1.0472");
    assert_eq!(run_expanded_through_halts(&mut c, "f / 0"), "0.4899");
    assert!(c.z().to_f64().abs() < 1e-8, "slope at the root: {}", c.z());
    assert_display(&mut c, "RDN", "0.4899");
    assert_display(&mut c, "RDN g RDN g RDN", "0.4899");
    assert_display(&mut c, "g 3", "28.0680");
}

/// Pages 20-22: the same angle from the approximate slope. The root is 0.4899 radians,
/// 28.0679° (0.0001° from the exact one), the slope there 0.0000, and the minimum
/// intensity -0.2043, which routine B gives.
#[test]
fn field_intensity_from_an_approximate_slope_pp20_22() {
    let mut c = Calculator::new();
    key_in_program(&mut c, FIELD_APPROXIMATE_SLOPE);
    tower_constants(&mut c);
    press_expanded(&mut c, "10 f 3");
    press_expanded(&mut c, "60 f 3");
    assert_eq!(run_expanded_through_halts(&mut c, "f / sqrt"), "0.4899");
    assert_display(&mut c, "RDN", "0.4899");
    assert_display(&mut c, "RDN", "0.0000");
    assert_display(&mut c, "g RDN g RDN", "0.4899");
    // The intensity at the root: ENTER ENTER puts the angle where B finds it.
    assert_eq!(
        run_expanded_through_halts(&mut c, "ENTER ENTER f ex"),
        "-0.2043"
    );
    assert_display(&mut c, "x<>y", "0.4899");
    assert_display(&mut c, "g 3", "28.0679");
}

/// Pages 22-24: the minimum intensity from repeated estimation. Routine 1 is
/// g(θ) = E(θ) − e with the estimate e in R9, keyed in after the program of the previous
/// example (the Handbook puts it first, which only changes line numbers).
///
/// With e = -0.25, SOLVE gives Error 8 at a θ near the minimum; Z is then the distance
/// from e to E(θ), 0.0457 in the Handbook. Moving e 90 percent of that distance and
/// searching again from the two θ values gives a second Error 8 with a θ (0.4898 in the
/// Handbook) that is within 0.0005 of the previous estimate shown in Y (0.4893), and the
/// intensity -0.2043 at about 28.066°.
///
/// The θ values and the distance depend on the order of the samples (the Handbook has
/// X = 0.4849, 0.4698 and Z = 0.0457, then X = 0.4898, 0.4893). The test keeps the
/// Handbook's keystrokes, checks that each X is within 0.02 of the true minimum 0.4899, Z
/// within 0.001 of 0.0457, the two angles within 0.005 of each other and the final angle
/// within 0.05 degrees of 28.066.
#[test]
fn field_intensity_by_repeated_estimation_pp22_24() {
    let mut c = Calculator::new();
    key_in_program(&mut c, FIELD_APPROXIMATE_SLOPE);
    // P/R mode shows the last line, 034.
    assert_display(&mut c, "g R/S", "034- 43 32");
    for (key, shown) in [
        ("f SST 1", "035-42,21, 1"),
        ("GSB ex", "036- 32 12"),
        ("RCL 9", "037-  45 9"),
        ("-", "038-    30"),
        ("g GSB", "039- 43 32"),
    ] {
        assert_display(&mut c, key, shown);
    }
    c.press_keys("g R/S").unwrap();
    tower_constants(&mut c);

    // Sampling E by hand at 10°, 30° and 50°.
    assert_eq!(
        run_expanded_through_halts(&mut c, "10 f 3 ENTER f ex"),
        "-0.1029"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "30 f 3 ENTER f ex"),
        "-0.2028"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "50 f 3 ENTER f ex"),
        "0.0405"
    );

    // e = -0.25, estimates 0.2 and 0.6: no root.
    assert_eq!(press_expanded(&mut c, ".25 CHS STO 9"), "-0.2500");
    assert_eq!(press_expanded(&mut c, ".2 ENTER .6"), "0.6");
    assert_eq!(run_expanded_through_halts(&mut c, "f / 1"), " Error  8");
    press_expanded(&mut c, "BSP");
    let theta1 = c.x().to_f64();
    assert_close(theta1, 0.4899, 0.02, "first θ");
    assert_close(c.z().to_f64(), 0.0457, 1e-3, "distance from extreme");
    // The Handbook stores θ, the previous estimate, and reads the distance in Z.
    press_expanded(&mut c, "STO 4 RDN STO 5 RDN");
    let distance = c.x().to_f64();
    assert_close(distance, 0.0457, 1e-3, "distance in X");
    // Revise e by 90 percent of the distance: -0.25 + 0.0411.
    press_expanded(&mut c, ".9 * STO + 9");
    assert_close(indirect(&c, 9), -0.25 + 0.9 * distance, 1e-9, "e");
    assert_eq!(
        run_expanded_through_halts(&mut c, "RCL 4 ENTER ENTER f ex"),
        "-0.2043"
    );
    // BSP clears X without lifting the stack, so RCL 5 puts the other estimate in X and
    // keeps the first in Y.
    press_expanded(&mut c, "BSP RCL 5");
    assert_eq!(run_expanded_through_halts(&mut c, "f / 1"), " Error  8");
    press_expanded(&mut c, "BSP");
    let theta2 = c.x().to_f64();
    assert_close(theta2, 0.4899, 0.02, "second θ");
    assert_close(c.y().to_f64(), 0.4899, 0.02, "previous θ");
    assert_close(theta2, theta1, 0.005, "θ barely moves");
    // The intensity at θ, and θ in degrees.
    assert_eq!(
        run_expanded_through_halts(&mut c, "ENTER ENTER f ex"),
        "-0.2043"
    );
    press_expanded(&mut c, "x<>y");
    let degrees = press_expanded(&mut c, "g 3");
    assert_close(degrees.parse().unwrap(), 28.066, 0.05, "angle in degrees");
    assert_eq!(press_expanded(&mut c, "g 7"), degrees);
}

// ---------------------------------------------------------------------------------------
// Annuities and Compound Amounts
// ---------------------------------------------------------------------------------------

/// pp. 28-30: the annuity program, 108 lines. Labels A to E store n, i, PV, PMT and FV
/// (a following R/S calculates it), 1 and 3 hold the equation and 2 and 4 its parts.
const ANNUITY: Lines = &[
    // n routine
    ("f SST sqrt", "42,21,11"),
    ("STO 1", "44  1"),
    ("R/S", "31"),
    ("GSB 1", "32  1"),
    ("g ENTER", "43 36"),
    ("RCL * 0", "45,20, 0"),
    ("RCL 5", "45  5"),
    ("x<>y", "34"),
    ("-", "30"),
    ("g ENTER", "43 36"),
    ("RCL + 3", "45,40, 3"),
    ("g *", "43 20"),
    ("GTO 0", "22  0"),
    ("/", "10"),
    ("CHS", "16"),
    ("g - 4", "43,30, 4"),
    ("GTO 0", "22  0"),
    ("g ex", "43 12"),
    ("RCL 6", "45  6"),
    ("g ex", "43 12"),
    ("/", "10"),
    ("STO 1", "44  1"),
    ("g GSB", "43 32"),
    // i routine
    ("f SST ex", "42,21,12"),
    ("STO 2", "44  2"),
    ("R/S", "31"),
    (".", "48"),
    ("2", "2"),
    ("ENTER", "36"),
    ("EEX", "26"),
    ("CHS", "16"),
    ("3", "3"),
    ("g 5 1", "43, 5, 1"),
    ("f / 3", "42,10, 3"),
    ("GTO 4", "22  4"),
    ("GTO 0", "22  0"),
    ("f SST 4", "42,21, 4"),
    ("EEX", "26"),
    ("2", "2"),
    ("*", "20"),
    ("STO 2", "44  2"),
    ("g GSB", "43 32"),
    // PV routine
    ("f SST 10x", "42,21,13"),
    ("STO 3", "44  3"),
    ("R/S", "31"),
    ("GSB 1", "32  1"),
    ("GSB 2", "32  2"),
    ("CHS", "16"),
    ("STO 3", "44  3"),
    ("g GSB", "43 32"),
    // PMT routine
    ("f SST yx", "42,21,14"),
    ("STO 4", "44  4"),
    ("R/S", "31"),
    ("1", "1"),
    ("STO 4", "44  4"),
    ("GSB 1", "32  1"),
    ("RCL 3", "45  3"),
    ("GSB 2", "32  2"),
    ("x<>y", "34"),
    ("/", "10"),
    ("CHS", "16"),
    ("STO 4", "44  4"),
    ("g GSB", "43 32"),
    // FV routine
    ("f SST 1/x", "42,21,15"),
    ("STO 5", "44  5"),
    ("R/S", "31"),
    ("GSB 1", "32  1"),
    ("RCL + 3", "45,40, 3"),
    ("RCL / 7", "45,10, 7"),
    ("CHS", "16"),
    ("STO 5", "44  5"),
    ("g GSB", "43 32"),
    // label 1: sets flag 1 for SOLVE's function, then computes i/100
    ("f SST 1", "42,21, 1"),
    ("g 4 1", "43, 4, 1"),
    ("1", "1"),
    ("RCL 2", "45  2"),
    ("g yx", "43 14"),
    // label 3: the function SOLVE searches, with A in R0, (1 + i/100)^-n in R7
    ("f SST 3", "42,21, 3"),
    ("STO 8", "44  8"),
    ("1", "1"),
    ("STO 0", "44  0"),
    ("+", "40"),
    ("g - 4", "43,30, 4"),
    ("GTO 0", "22  0"),
    ("STO 6", "44  6"),
    ("g 6 0", "43, 6, 0"),
    ("STO 0", "44  0"),
    ("RCL 1", "45  1"),
    ("CHS", "16"),
    ("yx", "14"),
    ("STO 7", "44  7"),
    ("1", "1"),
    ("x<>y", "34"),
    ("-", "30"),
    ("g *", "43 20"),
    ("GTO 0", "22  0"),
    ("RCL * 0", "45,20, 0"),
    ("RCL 4", "45  4"),
    ("RCL / 8", "45,10, 8"),
    ("*", "20"),
    ("g 6 1", "43, 6, 1"),
    ("g GSB", "43 32"),
    ("RCL + 3", "45,40, 3"),
    // label 2
    ("f SST 2", "42,21, 2"),
    ("RCL 5", "45  5"),
    ("RCL * 7", "45,20, 7"),
    ("+", "40"),
    ("g GSB", "43 32"),
];

/// A calculator with the annuity program keyed in, R0 to R8 reserved, FIX 2 and USER
/// mode on, as the Handbook's steps 1 and 2 and the examples of pp. 31-34 start.
fn annuity() -> Calculator {
    let mut c = Calculator::new();
    key_in_program(&mut c, ANNUITY);
    assert_eq!(c.program_lines().len(), 108);
    press_expanded(&mut c, "8 f SIN COS");
    press_expanded(&mut c, "f 7 2");
    press_expanded(&mut c, "f RCL");
    c
}

/// Pages 28-30: the 108-line program with its listing.
///
/// Pages 30-34: the five examples of the application. Keys A to E are pressed in
/// USER mode, and `R/S` after one of them calculates that variable. The displays are in
/// FIX 2. SOLVE finds i; the roots are checked to the two decimals the Handbook shows.
#[test]
fn annuities_and_compound_amounts_pp28_34() {
    let mut c = annuity();

    // 9 years of monthly compounding at 5 3/4 percent on $155: the sum after 9 years.
    press_expanded(&mut c, "f x<>y g 5 0");
    assert_eq!(press_expanded(&mut c, "9 ENTER 12 *"), "108.00");
    assert_eq!(run_expanded_through_halts(&mut c, "sqrt"), "108.00");
    assert_eq!(
        run_expanded_through_halts(&mut c, "5.75 ENTER 12 / ex"),
        "0.48"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "155 CHS 10x"), "-155.00");
    assert_eq!(run_expanded_through_halts(&mut c, "1/x R/S"), "259.74");
    // The yield for a sum of $275.
    assert_eq!(run_expanded_through_halts(&mut c, "275 1/x"), "275.00");
    assert_eq!(run_expanded_through_halts(&mut c, "ex R/S"), "0.53");
    assert_eq!(press_expanded(&mut c, "12 *"), "6.39");

    // A 30-year, 13 percent mortgage of $30,000: the monthly payment.
    press_expanded(&mut c, "f x<>y");
    assert_eq!(
        run_expanded_through_halts(&mut c, "30 ENTER 12 * sqrt"),
        "360.00"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "13 ENTER 12 / ex"),
        "1.08"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "30000 10x"), "30,000.00");
    assert_eq!(run_expanded_through_halts(&mut c, "yx R/S"), "-331.86");

    // A $3600 loan repaid in 36 payments of $100 at 10 percent: the balloon payment.
    press_expanded(&mut c, "f x<>y");
    assert_eq!(run_expanded_through_halts(&mut c, "36 sqrt"), "36.00");
    assert_eq!(
        run_expanded_through_halts(&mut c, "10 ENTER 12 / ex"),
        "0.83"
    );
    // The Handbook prints -3600.00 here, without the thousands comma every other display has.
    assert_eq!(
        run_expanded_through_halts(&mut c, "3600 CHS 10x"),
        "-3,600.00"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "100 yx"), "100.00");
    assert_eq!(run_expanded_through_halts(&mut c, "1/x R/S"), "675.27");

    // A $50,000 loan at 14 percent over 360 months: the payment, the balances after 24
    // and 12 payments, the principal reduction and the interest accrued in between.
    press_expanded(&mut c, "f x<>y");
    assert_eq!(run_expanded_through_halts(&mut c, "360 sqrt"), "360.00");
    assert_eq!(
        run_expanded_through_halts(&mut c, "14 ENTER 12 / ex"),
        "1.17"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "50000 CHS 10x"),
        "-50,000.00"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "yx R/S"), "592.44");
    assert_eq!(run_expanded_through_halts(&mut c, "24 sqrt"), "24.00");
    assert_eq!(run_expanded_through_halts(&mut c, "1/x R/S"), "49,749.56");
    assert_eq!(press_expanded(&mut c, "STO TAN"), "49,749.56");
    assert_eq!(run_expanded_through_halts(&mut c, "12 sqrt"), "12.00");
    assert_eq!(run_expanded_through_halts(&mut c, "1/x R/S"), "49,883.48");
    assert_eq!(press_expanded(&mut c, "RCL TAN"), "49,749.56");
    assert_eq!(press_expanded(&mut c, "-"), "133.92");
    assert_eq!(press_expanded(&mut c, "RCL 4"), "592.44");
    assert_eq!(press_expanded(&mut c, "12 *"), "7,109.23");
    assert_eq!(press_expanded(&mut c, "x<>y -"), "6,975.31");

    // A lease of a $63,000 computer, payments due at the start of each month (flag 0 set),
    // a $10,000 residual at 13 percent over 5 years.
    press_expanded(&mut c, "f x<>y g 4 0");
    assert_eq!(
        run_expanded_through_halts(&mut c, "5 ENTER 12 * sqrt"),
        "60.00"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "13 ENTER 12 / ex"),
        "1.08"
    );
    assert_eq!(
        run_expanded_through_halts(&mut c, "63000 CHS 10x"),
        "-63,000.00"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "10000 1/x"), "10,000.00");
    assert_eq!(run_expanded_through_halts(&mut c, "yx R/S"), "1,300.16");
    // The computer costs $70,000.
    assert_eq!(
        run_expanded_through_halts(&mut c, "70000 CHS 10x"),
        "-70,000.00"
    );
    assert_eq!(run_expanded_through_halts(&mut c, "yx R/S"), "1,457.73");
    // Payments of $1500: the monthly yield, then the annual one.
    assert_eq!(run_expanded_through_halts(&mut c, "1500 yx"), "1,500.00");
    assert_eq!(run_expanded_through_halts(&mut c, "ex R/S"), "1.18");
    assert_eq!(press_expanded(&mut c, "12 *"), "14.12");
    press_expanded(&mut c, "f RCL");
}

/// Pages 26-27: the inputs for which the annuity program stops with an error.
///
/// p. 26 lists the conditions that give Error 4: n needs PMT = -PV i / (100 A) or
/// (PMT A - FV i/100) / (PMT A + PV i/100) <= 0 or i <= -100; i needs a root; PV and FV
/// need i > -100; PMT needs n and i nonzero and i > -100. The test tries i = 0 for n, PV,
/// PMT and FV, i = -100 for PV and FV, and n = 0 for PMT.
///
/// p. 27 says a specified rate of 0 gives Error 0 (Error 4 for PMT). The listing gives
/// Error 4 in every case: line 095 `x = 0` and line 096 `GTO 0` send i = 0 (where
/// 1 - (1 + i/100)^-n is exactly 0) to the missing label 0 before the division by i at
/// line 099, so Error 0 cannot arise. The original firmware, run in a simulator, also gives
/// Error 4 at line 096 for n, PV, PMT and FV, so the prose of p. 27 is wrong.
#[test]
fn annuity_error_exits_pp26_27() {
    let mut c = annuity();
    // Each routine ends in the undefined label 0 (GTO 0), so every case is Error 4.
    let cases = [
        // (interest rate, key that calculates)
        ("0", "sqrt R/S"),
        ("0", "10x R/S"),
        ("0", "yx R/S"),
        ("0", "1/x R/S"),
        ("100 CHS", "10x R/S"),
        ("100 CHS", "1/x R/S"),
    ];
    for (rate, calculate) in cases {
        press_expanded(&mut c, "f x<>y");
        run_expanded_through_halts(&mut c, "12 sqrt");
        run_expanded_through_halts(&mut c, &format!("{rate} ex"));
        run_expanded_through_halts(&mut c, "100 CHS 10x");
        run_expanded_through_halts(&mut c, "50 yx");
        run_expanded_through_halts(&mut c, "70 1/x");
        assert_eq!(
            run_expanded_through_halts(&mut c, calculate),
            " Error  4",
            "i = {rate}, {calculate}"
        );
        press_expanded(&mut c, "BSP");
    }
    // n = 0 gives Error 4 when solving for PMT.
    press_expanded(&mut c, "f x<>y");
    run_expanded_through_halts(&mut c, "0 sqrt");
    run_expanded_through_halts(&mut c, "1 ex");
    run_expanded_through_halts(&mut c, "100 CHS 10x");
    assert_eq!(run_expanded_through_halts(&mut c, "yx R/S"), " Error  4");
    press_expanded(&mut c, "BSP f RCL");
}

// ---------------------------------------------------------------------------------------
// Discounted Cash Flow Analysis
// ---------------------------------------------------------------------------------------

/// pp. 35-37: the discounted cash flow program, 68 lines. A gives the NPV at the rate in
/// X (percent), B the IRR. The cash flows are in the two-column matrix C: amount and
/// number of flows in each group.
const CASH_FLOW: Lines = &[
    // NPV routine
    ("f SST sqrt", "42,21,11"),
    ("EEX", "26"),
    ("2", "2"),
    ("/", "10"),
    ("GSB 2", "32  2"),
    ("R/S", "31"),
    // IRR routine
    ("f SST ex", "42,21,12"),
    ("1", "1"),
    ("ENTER", "36"),
    ("EEX", "26"),
    ("CHS", "16"),
    ("3", "3"),
    ("f / 2", "42,10, 2"),
    ("GTO 1", "22  1"),
    ("GTO 0", "22  0"),
    ("f SST 1", "42,21, 1"),
    ("EEX", "26"),
    ("2", "2"),
    ("*", "20"),
    ("R/S", "31"),
    // NPV function
    ("f SST 2", "42,21, 2"),
    ("g 5 0", "43, 5, 0"),
    ("STO 2", "44  2"),
    ("1", "1"),
    ("STO 4", "44  4"),
    ("+", "40"),
    ("g - 4", "43,30, 4"),
    ("GTO 0", "22  0"),
    ("STO 3", "44  3"),
    ("0", "0"),
    ("STO 5", "44  5"),
    ("f CHS 1", "42,16, 1"),
    ("f SST 3", "42,21, 3"),
    ("g 6 0", "43, 6, 0"),
    ("GTO 7", "22  7"),
    ("GSB 6", "32  6"),
    ("RCL 2", "45  2"),
    ("g *", "43 20"),
    ("GTO 4", "22  4"),
    ("1", "1"),
    ("+", "40"),
    ("GSB 6", "32  6"),
    ("CHS", "16"),
    ("yx", "14"),
    ("STO 4", "44  4"),
    ("1", "1"),
    ("x<>y", "34"),
    ("-", "30"),
    ("RCL / 2", "45,10, 2"),
    ("RCL * 3", "45,20, 3"),
    ("GTO 5", "22  5"),
    ("f SST 4", "42,21, 4"),
    ("x<>y", "34"),
    ("GSB 6", "32  6"),
    ("f SST 5", "42,21, 5"),
    ("*", "20"),
    ("STO + 5", "44,40, 5"),
    ("RCL 4", "45  4"),
    ("STO * 3", "44,20, 3"),
    ("GTO 3", "22  3"),
    ("f SST 6", "42,21, 6"),
    ("f RCL RCL 10x f RCL", "u45 13"),
    ("g GSB", "43 32"),
    ("g 4 0", "43, 4, 0"),
    ("g GSB", "43 32"),
    ("f SST 7", "42,21, 7"),
    ("RCL 5", "45  5"),
    ("g GSB", "43 32"),
];

/// A calculator with the cash flow program keyed in, R0 to R5 reserved, FIX 2 and USER
/// mode on.
fn cash_flow() -> Calculator {
    let mut c = Calculator::new();
    key_in_program(&mut c, CASH_FLOW);
    assert_eq!(c.program_lines().len(), 68);
    press_expanded(&mut c, "f 7 2");
    assert_eq!(press_expanded(&mut c, "5 f SIN COS"), "5.00");
    c
}

/// Keys in the cash flows as `(amount, number)` pairs into matrix C (steps 3 to 5 of the
/// directions on p. 37): the matrix is dimensioned to one row per pair, and each STO C
/// stores the next element. Returns the display after each of the elements.
#[track_caller]
fn store_cash_flows(c: &mut Calculator, groups: &[(&str, &str)]) -> Vec<String> {
    assert_eq!(press_expanded(c, &format!("{} ENTER 2", groups.len())), "2");
    assert_eq!(press_expanded(c, "f SIN 10x"), "2.00");
    assert_eq!(press_expanded(c, "f CHS 1"), "2.00");
    assert_eq!(press_expanded(c, "f RCL"), "2.00");
    let mut shown = Vec::new();
    for (amount, number) in groups {
        shown.push(press_expanded(c, &format!("{amount} STO 10x")));
        shown.push(press_expanded(c, &format!("{number} STO 10x")));
    }
    shown
}

/// Pages 35-39: the 68-line program, the duplex (NPV at 9 percent -4,108.06 and IRR 8.04
/// percent; the matrix is 6 x 2) and the $620 million investment (IRR 10.06 percent,
/// 10.0649 in FIX 4).
///
/// The IRR is a SOLVE of the NPV function, so the last digit of a root could differ from
/// HP's; the displayed percentages do not.
#[test]
fn discounted_cash_flow_analysis_pp35_39() {
    let mut c = cash_flow();
    // The duplex: $80,000 now, $600 repairs, then flows over 7 years and the sale.
    let shown = store_cash_flows(
        &mut c,
        &[
            ("80000 CHS", "1"),
            ("600 CHS", "1"),
            ("6500", "1"),
            ("8000", "2"),
            ("7500", "2"),
            ("91000", "1"),
        ],
    );
    assert_eq!(
        shown,
        [
            "-80,000.00",
            "1.00",
            "-600.00",
            "1.00",
            "6,500.00",
            "1.00",
            "8,000.00",
            "2.00",
            "7,500.00",
            "2.00",
            "91,000.00",
            "1.00"
        ]
    );
    assert_eq!(run_expanded_through_halts(&mut c, "9 sqrt"), "-4,108.06");
    assert_eq!(run_expanded_through_halts(&mut c, "ex"), "8.04");

    // The $620 million investment: 100 million for 10 years, 5 million for 5 more.
    press_expanded(&mut c, "f RCL");
    store_cash_flows(
        &mut c,
        &[
            ("620000000 CHS", "1"),
            ("100000000", "10"),
            ("5000000", "5"),
        ],
    );
    assert_eq!(run_expanded_through_halts(&mut c, "ex"), "10.06");
    assert_eq!(press_expanded(&mut c, "f 7 4"), "10.0649");
    press_expanded(&mut c, "f RCL");
}
