//! Matrix arithmetic that follows the firmware's 13-digit working, with readings from an
//! original HP-15C (check 62 of `docs/checks-round3.md`) and from the HP-15C ROM in a
//! simulator (2026-12-14).

mod common;

use common::{Numbers, assert_display};
use hp15c_core::{Calculator, MatrixName};

/// The stored element `(i, j)` of `name` as text, with all 10 digits.
fn element(c: &Calculator, name: MatrixName, i: usize, j: usize) -> String {
    let m = c.matrix(name);
    m.elements()[i * m.cols() + j].to_string()
}

/// Check 62: the inverse of the 3 x 3 Hilbert matrix keyed as divisions. The real
/// calculator gives B(1, 1) = 9000000062, B(2, 2) = 1920000017 and B(3, 3) = 1800000015,
/// and the determinant 4629629590.
#[test]
fn hilbert_inverse_matches_the_real_calculator_digit_for_digit() {
    let mut c = Calculator::new();
    c.press_keys("3 ENTER 3 f SIN sqrt f CHS 1 f RCL").unwrap();
    for (i, j) in (0..9).map(|k| (k / 3, k % 3)) {
        let n = i + j + 1;
        let keys = if n == 1 {
            "1 STO sqrt".to_string()
        } else {
            format!("1 ENTER {n} / STO sqrt")
        };
        c.press_keys(&keys).unwrap();
    }
    c.press_keys("f RCL f EEX ex RCL CHS sqrt").unwrap();
    assert_display(&mut c, "f CHS 9", "0.0005");
    assert_eq!(c.x().to_string(), "4.629629590E-4");
    c.press_keys("RCL CHS sqrt 1/x").unwrap();
    assert_eq!(element(&c, MatrixName::B, 0, 0), "9.000000062E0");
    assert_eq!(element(&c, MatrixName::B, 1, 1), "1.920000017E2");
    assert_eq!(element(&c, MatrixName::B, 2, 2), "1.800000015E2");
}
