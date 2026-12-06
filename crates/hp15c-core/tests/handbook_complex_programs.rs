//! Programs that run in Complex mode, keyed in in P/R mode with their listings checked and
//! then run: Problems 2 and 3 of Section 11 of the HP-15C Owner's Handbook (p. 136) and
//! the applications of Section 3 of the Advanced Functions Handbook (pp. 65-81). Page
//! numbers are the printed ones.
//!
//! Applications left out, with the feature each needs:
//! - Contour integrals (pp. 73-76): the integral, f ∫.
//! - Complex potentials (pp. 76-81): matrices and SOLVE.

mod common;

use common::{assert_display, assert_parts, key_in_program, run_to_stop};
use hp15c_core::{Calculator, MatrixName};

/// Problem 2, p. 136: the linear fractional transformation w = (2z + 1) / (5z + 3), for
/// z = 1 + 2i, gives 0.3902 + 0.0122i. R/S stops with the real part showing and the
/// next R/S swaps in the imaginary part.
#[test]
fn linear_fractional_transformation() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("ENTER", "36"),
            ("ENTER", "36"),
            ("2", "2"),
            ("*", "20"),
            ("1", "1"),
            ("+", "40"),
            ("x<>y", "34"),
            ("5", "5"),
            ("*", "20"),
            ("3", "3"),
            ("+", "40"),
            ("/", "10"),
            ("R/S", "31"),
            ("f -", "42 30"),
            ("g GSB", "43 32"),
        ],
    );
    // z = 1 + 2i; the program stops showing the real part of w.
    c.press_keys("1 ENTER 2 f TAN f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "0.3902");
    // R/S carries on: Re⇄Im puts the imaginary part into the display.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "0.0122");
    // Another Re⇄Im restores w.
    assert_display(&mut c, "f -", "0.3902");
    assert_parts(&mut c, "0.3902", "0.0122");

    // Real z works too: z = 1 gives 3/8.
    c.press_keys("1 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "0.3750");
}

/// Problem 3, p. 136: the Horner program of p. 80, 5z^4 + 2z^3, in Complex mode. For
/// z = 7 + 0i it gives 12,691.0000 + 0.0000i, and for z = 1 + i it gives -24 + 4i.
#[test]
fn horner_program_in_complex_mode() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST ex", "42,21,12"),
            ("5", "5"),
            ("*", "20"),
            ("2", "2"),
            ("+", "40"),
            ("*", "20"),
            ("*", "20"),
            ("*", "20"),
            ("g GSB", "43 32"),
        ],
    );
    // Complex mode first, then z = 7 + 0i in all four stack levels.
    c.press_keys("g 4 8 7 ENTER ENTER ENTER").unwrap();
    c.press_keys("f ex").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "12,691.0000", "0.0000");

    // z = 1 + i: a complex number in X is copied down the stack with ENTER.
    c.press_keys("1 ENTER 1 f TAN ENTER ENTER ENTER").unwrap();
    c.press_keys("f ex").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "-24.0000", "4.0000");
}

/// Advanced Functions Handbook, nth roots of a complex number (pp. 67-69): the program
/// sets Complex mode itself (SF 8), and the roots of 1 for n = 100 are z0 = 1,
/// z1 = 0.9980 + 0.0628i and z50 = -1.
#[test]
fn nth_roots_of_a_complex_number() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("x<>y", "34"),
            ("1/x", "15"),
            ("g ENTER", "43 36"),
            ("RDN", "33"),
            ("g 4 8", "43, 4, 8"),
            ("yx", "14"),
            ("STO 2", "44  2"),
            ("f -", "42 30"),
            ("STO 3", "44  3"),
            ("3", "3"),
            ("6", "6"),
            ("0", "0"),
            ("g RDN", "43 33"),
            ("/", "10"),
            ("STO 4", "44  4"),
            ("0", "0"),
            ("STO TAN", "44 25"),
            ("f SST 0", "42,21, 0"),
            ("RCL 4", "45  4"),
            ("RCL * TAN", "45,20,25"),
            ("f -", "42 30"),
            ("g BSP", "43 35"),
            ("1", "1"),
            ("g 7", "43  7"),
            ("f 1", "42  1"),
            ("RCL 2", "45  2"),
            ("RCL 3", "45  3"),
            ("f TAN", "42 25"),
            ("*", "20"),
            ("RCL TAN", "45 25"),
            ("x<>y", "34"),
            ("1", "1"),
            ("STO + TAN", "44,40,25"),
            ("RDN", "33"),
            ("R/S", "31"),
            ("GTO 0", "22  0"),
        ],
    );
    assert!(!c.is_complex_mode());

    // n = 100 and z = 1 (purely real, in Real mode): the program turns Complex mode on.
    c.press_keys("1 0 0 ENTER 1 f sqrt").unwrap();
    run_to_stop(&mut c);
    assert!(c.is_complex_mode());
    assert_parts(&mut c, "1.0000", "0.0000");

    // R/S gives z1, with its number 1 in Y.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "0.9980", "0.0628");
    assert_eq!(c.y().to_f64(), 1.0);

    // Root number 50 is -1.
    c.press_keys("5 0 STO TAN R/S").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "-1.0000", "0.0000");
    assert_eq!(c.y().to_f64(), 50.0);
    // R/S goes on to root 51, between a half turn and a full turn.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.y().to_f64(), 51.0);
    assert_parts(&mut c, "-0.9980", "-0.0628");
}

/// Advanced Functions Handbook, solving an equation for its complex roots (pp. 69-73):
/// Newton's iteration for z + 9 + 8e^-z = 0. Program A starts with CF 8 and ends by
/// turning Complex mode on with `I`, so one program clears and sets flag 8. The programs
/// are run through the USER-mode keys A, B and C.
///
/// The residual of n = 0 is printed as 1.0000 -10. The residuals of n = 1 to 5 (up to
/// 2e-9) depend on the last digits of z, so only a bound is checked (accuracy limit of
/// pp. 63-64).
#[test]
fn newton_iteration_for_complex_roots() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            // Program A: A(n) = -ln((2n + 1/2) pi / 8) + i (2n + 1/2) pi.
            ("f SST sqrt", "42,21,11"),
            ("g 5 8", "43, 5, 8"),
            ("ENTER", "36"),
            ("+", "40"),
            (".", "48"),
            ("5", "5"),
            ("+", "40"),
            ("g EEX", "43 26"),
            ("*", "20"),
            ("ENTER", "36"),
            ("STO 1", "44  1"),
            ("8", "8"),
            ("/", "10"),
            ("g ex", "43 12"),
            ("CHS", "16"),
            ("STO 0", "44  0"),
            ("x<>y", "34"),
            ("f TAN", "42 25"),
            ("g GSB", "43 32"),
            // Program B: the next approximation z(k+1).
            ("f SST ex", "42,21,12"),
            ("ENTER", "36"),
            ("ENTER", "36"),
            ("RCL 1", "45  1"),
            ("f -", "42 30"),
            ("x<>y", "34"),
            ("9", "9"),
            ("+", "40"),
            ("/", "10"),
            ("g ENTER", "43 36"),
            ("x<>y", "34"),
            ("g ex", "43 12"),
            ("*", "20"),
            ("x<>y", "34"),
            ("RCL 1", "45  1"),
            ("f -", "42 30"),
            ("RCL + 0", "45,40, 0"),
            ("-", "30"),
            ("g ENTER", "43 36"),
            ("RDN", "33"),
            ("+", "40"),
            ("x<>y", "34"),
            ("1", "1"),
            ("0", "0"),
            ("+", "40"),
            ("/", "10"),
            ("+", "40"),
            ("g GSB", "43 32"),
            // Program C: the residual |e^z + 8 / (z + 9)|.
            ("f SST 10x", "42,21,13"),
            ("ENTER", "36"),
            ("ex", "12"),
            ("9", "9"),
            ("g ENTER", "43 36"),
            ("+", "40"),
            ("8", "8"),
            ("x<>y", "34"),
            ("/", "10"),
            ("+", "40"),
            ("g CHS", "43 16"),
            ("g GSB", "43 32"),
        ],
    );
    // 59 lines; the program is run in USER mode, as the Handbook does.
    assert_eq!(c.program_lines().len(), 59);
    c.press_keys("f RCL").unwrap();
    assert!(!c.is_complex_mode());

    // n = 0: A(0) = 1.6279 + 1.5708i, then three iterations.
    c.press_keys("0 sqrt").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "1.6279");
    assert!(c.is_complex_mode());
    assert_parts(&mut c, "1.6279", "1.5708");
    c.press_keys("ex").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "-0.1487");
    c.press_keys("ex").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "-0.1497");
    c.press_keys("ex").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "-0.1497", "2.8319");
    // C gives the residual, and x<>y restores z.
    c.press_keys("10x").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "1.0000 -10");
    assert_display(&mut c, "x<>y", "-0.1497");
    assert_parts(&mut c, "-0.1497", "2.8319");

    // The table of p. 72: n, A(n) and the root, each to 4 decimals. The table prints
    // Re A(5) as -1.1467, a misprint: -ln(10.5 pi / 8) = -1.4167, and A(n) and the root
    // then differ by about as much as for n = 3 and 4.
    let table = [
        (1, ("0.0184", "7.8540"), ("-0.4198", "8.6361")),
        (2, ("-0.5694", "14.1372"), ("-0.7430", "14.6504")),
        (3, ("-0.9371", "20.4204"), ("-1.0236", "20.7868")),
        (4, ("-1.2054", "26.7035"), ("-1.2553", "26.9830")),
        (5, ("-1.4167", "32.9867"), ("-1.4486", "33.2103")),
    ];
    for (n, a, root) in table {
        c.press_keys(&format!("{n} sqrt")).unwrap();
        run_to_stop(&mut c);
        assert_parts(&mut c, a.0, a.1);
        for _ in 0..8 {
            c.press_keys("ex").unwrap();
            run_to_stop(&mut c);
        }
        assert_parts(&mut c, root.0, root.1);
        c.press_keys("10x").unwrap();
        run_to_stop(&mut c);
        assert!(c.x().to_f64() < 1e-8, "n = {n}: residual {:?}", c.display());
        c.press_keys("x<>y").unwrap();
    }
    c.press_keys("f RCL").unwrap();
}

/// A program that sets and clears flag 8 itself, as the Handbooks' programs do (nth roots
/// and Newton's iteration above): the C annunciator follows the flag at each stop, and
/// CF 8 discards the imaginary stack (Owner's Handbook p. 121).
#[test]
fn program_sets_and_clears_complex_mode() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            ("f SST sqrt", "42,21,11"),
            ("g 4 8", "43, 4, 8"),
            ("R/S", "31"),
            ("g 5 8", "43, 5, 8"),
            ("R/S", "31"),
            ("g 4 8", "43, 4, 8"),
            ("g GSB", "43 32"),
        ],
    );
    c.press_keys("f sqrt").unwrap();
    run_to_stop(&mut c);
    assert!(c.is_complex_mode());
    assert!(c.display().annunciators.complex);

    // 5 + 6i, then the program clears flag 8: the 6 is gone, the real stack stays.
    c.press_keys("5 ENTER 6 f TAN").unwrap();
    assert_parts(&mut c, "5.0000", "6.0000");
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert!(!c.is_complex_mode());
    assert!(!c.display().annunciators.complex);
    assert!(c.imaginary_stack().is_none());
    assert_eq!(c.display().text, "5.0000");

    // The last SF 8 starts a new, all-zero imaginary stack.
    c.press_keys("R/S").unwrap();
    run_to_stop(&mut c);
    assert!(c.is_complex_mode());
    assert_eq!(c.x().to_f64(), 5.0);
    assert_parts(&mut c, "5.0000", "0.0000");
}

/// Footnote of p. 133: pressing `f Re⇄Im` twice also activates Complex mode without
/// disturbing the stack, so the arc sine of 2.404 works with those keys instead of SF 8.
#[test]
fn re_im_twice_activates_complex_mode() {
    let mut c = Calculator::new();
    c.press_keys("1 ENTER 2 ENTER 3 ENTER 2 . 4 0 4").unwrap();
    assert!(!c.is_complex_mode());
    assert_display(&mut c, "f - f -", "2.4040");
    assert!(c.is_complex_mode());
    assert_eq!(c.y().to_f64(), 3.0);
    assert_eq!(c.z().to_f64(), 2.0);
    assert_display(&mut c, "g SIN", "1.5708");
    assert_parts(&mut c, "1.5708", "-1.5239");
}

/// Advanced Functions Handbook, storing and recalling complex numbers using a matrix
/// (pp. 65-66): "Store" (D) writes a + ib into a row of matrix C, "Recall" (E) reads it
/// back, both by an index k from the stack. The example stores 2 + 3i and 7 + 4i in a 5 x 2
/// matrix C, recalls both and adds them.
#[test]
fn storing_and_recalling_complex_numbers_using_a_matrix() {
    let mut c = Calculator::new();
    key_in_program(
        &mut c,
        &[
            // "Store": k in X, a + ib below it.
            ("f SST yx", "42,21,14"),
            ("f CHS 1", "42,16, 1"),
            ("STO 0", "44  0"),
            ("RDN", "33"),
            ("0", "0"),
            ("+", "40"),
            ("f RCL STO 10x f RCL", "u44 13"),
            ("f -", "42 30"),
            ("STO 10x", "44 13"),
            ("f -", "42 30"),
            ("g GSB", "43 32"),
            // "Recall": k in X; the result is a + ib.
            ("f SST 1/x", "42,21,15"),
            ("STO 0", "44  0"),
            ("g BSP", "43 35"),
            ("2", "2"),
            ("STO 1", "44  1"),
            ("RDN", "33"),
            ("0", "0"),
            ("+", "40"),
            ("RCL 10x", "45 13"),
            ("f -", "42 30"),
            ("f 5 1", "42, 5, 1"),
            ("g BSP", "43 35"),
            ("RCL 10x", "45 13"),
            ("g GSB", "43 32"),
        ],
    );
    assert_eq!(c.program_lines().len(), 25);

    // C is 5 x 2, so it holds five complex numbers.
    assert_display(&mut c, "5 ENTER 2 f SIN 10x", "2.0000");
    assert_display(&mut c, "2 ENTER 3 f TAN", "2.0000");
    c.press_keys("1 f yx").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "2.0000");
    assert_display(&mut c, "7 ENTER 4 f TAN", "7.0000");
    c.press_keys("2 f yx").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "7.0000");
    // Both stores are in place: row k holds Re and Im.
    let element = |c: &Calculator, i: usize| c.matrix(MatrixName::C).elements()[i].to_f64();
    assert_eq!([0, 1, 2, 3].map(|i| element(&c, i)), [2.0, 3.0, 7.0, 4.0]);
    c.press_keys("1 f 1/x").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "2.0000", "3.0000");
    c.press_keys("2 f 1/x").unwrap();
    run_to_stop(&mut c);
    assert_parts(&mut c, "7.0000", "4.0000");
    assert_display(&mut c, "+", "9.0000");
    assert_parts(&mut c, "9.0000", "7.0000");

    // An index past the matrix is Error 3 and the stack is ready for another try: after
    // the error, the same number is stored with a valid index.
    c.press_keys("5 ENTER 6 f TAN 6 f yx").unwrap();
    run_to_stop(&mut c);
    assert_eq!(c.display().text, "Error 3");
    c.press_keys("ON").unwrap();
    c.press_keys("3 f yx").unwrap();
    run_to_stop(&mut c);
    assert_eq!([4, 5].map(|i| element(&c, i)), [5.0, 6.0]);
}
