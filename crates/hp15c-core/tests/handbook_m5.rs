//! Matrix descriptors and matrix memory checked against Section 12 of the HP-15C Owner's
//! Handbook ("Calculating With Matrices") and Appendices A, B and C. Page numbers are the
//! printed ones.
//!
//! This file covers dimensioning, descriptors, the result matrix and the memory pool, then
//! single matrix elements: STO and RCL through R0 and R1 or through the stack, USER mode
//! and the `u` program lines, register operations on elements, and descriptors in I.
//! Matrix arithmetic and the other matrix operations come in later steps.
//!
//! The letter keys A to E are `sqrt`, `ex`, `10x`, `yx` and `1/x`; `f CHS` is MATRIX,
//! `f EEX` is RESULT and `f SIN` is DIM. The Handbook shows B as `b` in the display.

mod common;

use common::{assert_display, assert_stack, key_in_program, reg, run_to_stop};
use hp15c_core::{
    Calculator, ElementArg, Error, MatrixName, Op, ProgramTextErrorKind, Real, Reg, RunState, Value,
};

const A: Value = Value::Matrix(MatrixName::A);
const B: Value = Value::Matrix(MatrixName::B);
const C: Value = Value::Matrix(MatrixName::C);

fn num(v: f64) -> Value {
    Value::Number(Real::from_f64(v).unwrap().value)
}

fn seven() -> Real {
    Real::from_scaled(false, 7, 0)
}

/// X, Y, Z and T.
fn stack(calc: &Calculator) -> [Value; 4] {
    [
        calc.x_value(),
        calc.y_value(),
        calc.z_value(),
        calc.t_value(),
    ]
}

/// Everything a failed operation must leave alone: the stack, LASTx, the storage
/// registers, I, the matrices and the result matrix.
fn snapshot(calc: &Calculator) -> String {
    let mut s = format!(
        "{:?} {:?} I={:?} result={:?} dd={}",
        stack(calc),
        calc.last_x_value(),
        calc.index_value(),
        calc.result_matrix(),
        calc.highest_register(),
    );
    for n in 0..=calc.highest_register() {
        s += &format!(" {:?}", calc.register_value_by_number(n));
    }
    for name in MatrixName::ALL {
        let m = calc.matrix(name);
        s += &format!(" {name}{:?}", (m.rows(), m.cols(), m.is_lu(), m.elements()));
    }
    s
}

/// Presses `keys`, which must end in `Error n`, and checks that nothing in the snapshot
/// changed. The next key (ON) only clears the error.
#[track_caller]
fn assert_fails(calc: &mut Calculator, keys: &str, n: u8) {
    let before = snapshot(calc);
    assert_display(calc, keys, &format!("Error {n}"));
    calc.press_keys("ON").unwrap();
    assert_eq!(snapshot(calc), before, "after the failed keys `{keys}`");
}

/// A number as separate digit keys: 12 is `1 2`.
fn digits(n: u32) -> String {
    n.to_string()
        .chars()
        .map(String::from)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Keys that dimension matrix `letter` (a key: `sqrt` for A) to `rows` × `cols`.
fn dim_keys(rows: u32, cols: u32, letter: &str) -> String {
    format!("{} ENTER {} f SIN {letter}", digits(rows), digits(cols))
}

/// A calculator with matrix A dimensioned `rows` × `cols`.
fn with_a(rows: u32, cols: u32) -> Calculator {
    let mut calc = Calculator::new();
    calc.press_keys(&dim_keys(rows, cols, "sqrt")).unwrap();
    calc
}

/// Asserts that dimensioning `letter` to `rows` × `cols` is Error 10 and changes nothing.
#[track_caller]
fn assert_dim_fails(calc: &mut Calculator, rows: u32, cols: u32, letter: &str) {
    calc.press_keys(&format!("{} ENTER {}", digits(rows), digits(cols)))
        .unwrap();
    assert_fails(calc, &format!("f SIN {letter}"), 10);
}

/// Rows and columns of a matrix.
fn dims(calc: &Calculator, name: MatrixName) -> (usize, usize) {
    let m = calc.matrix(name);
    (m.rows(), m.cols())
}

/// Runs the program from line 001 until it stops.
fn run_program(calc: &mut Calculator) {
    calc.press_keys("GTO CHS 0 0 0 R/S").unwrap();
    run_to_stop(calc);
}

/// Dimensioning A to 2×3, p. 142.
#[test]
fn dimension_a_to_2_by_3() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "2 ENTER", "2.0000");
    assert_display(&mut calc, "3", "3.");
    // f DIM A: the display shows X, which DIM leaves alone.
    assert_display(&mut calc, "f SIN sqrt", "3.0000");
    assert_eq!(dims(&calc, MatrixName::A), (2, 3));
    assert_eq!(calc.matrix(MatrixName::A).len(), 6);
    assert_eq!(calc.matrix(MatrixName::A).elements(), [Real::ZERO; 6]);
    assert_stack(&calc, [3.0, 2.0, 0.0, 0.0]);
    // The f before the letter key can be left out (p. 141, footnote).
    let mut again = Calculator::new();
    again.press_keys("2 ENTER 3 f SIN sqrt").unwrap();
    assert_eq!(dims(&again, MatrixName::A), (2, 3));
    let mut abbreviated = Calculator::new();
    abbreviated.press_keys("2 ENTER 3 f SIN f sqrt").unwrap();
    assert_eq!(dims(&abbreviated, MatrixName::A), (2, 3));
}

/// Displaying dimensions with RCL MATRIX and RCL DIM, p. 142.
#[test]
fn recall_matrix_and_dimensions() {
    let mut calc = with_a(2, 3);
    // B has not been dimensioned: `b 0 0`.
    assert_display(&mut calc, "RCL f CHS ex", "b     0   0");
    assert_eq!(calc.x_value(), B);
    // RCL DIM A: columns in X, rows in Y.
    assert_display(&mut calc, "RCL f SIN sqrt", "3.0000");
    assert_display(&mut calc, "x<>y", "2.0000");
    // The keystrokes in the Handbook leave out the f.
    assert_display(&mut calc, "RCL CHS sqrt", "A     2   3");
    assert_display(&mut calc, "RCL SIN sqrt", "3.0000");
    assert_display(&mut calc, "x<>y", "2.0000");
    // The five names and the 11-character layout of the display.
    for (letter, text) in [
        ("sqrt", "A     0   0"),
        ("ex", "b     0   0"),
        ("10x", "C     0   0"),
        ("yx", "d     0   0"),
        ("1/x", "E     0   0"),
    ] {
        let mut calc = Calculator::new();
        assert_display(&mut calc, &format!("RCL CHS {letter}"), text);
    }
    assert_display(&mut with_a(4, 4), "RCL CHS sqrt", "A     4   4");
    assert_display(&mut with_a(46, 1), "RCL CHS sqrt", "A    46   1");
}

/// The number accessors give zero (or Error 1, for registers) when a descriptor is there.
#[test]
fn number_accessors_with_a_descriptor() {
    let mut calc = with_a(2, 3);
    calc.press_keys("RCL CHS sqrt STO 4").unwrap();
    assert_eq!(calc.x_value(), A);
    assert_eq!(calc.x().to_f64(), 0.0);
    assert_eq!(calc.y().to_f64(), 3.0);
    let r4 = Reg::numbered(4).unwrap();
    assert_eq!(calc.register_value(r4), Ok(A));
    assert_eq!(calc.register(r4), Err(Error::ImproperMatrixOperation));
    assert_eq!(calc.register_value_by_number(4), Ok(A));
    assert_eq!(
        calc.register_by_number(4),
        Err(Error::ImproperMatrixOperation)
    );
    let r5 = Reg::numbered(5).unwrap();
    assert_eq!(calc.register(r5).unwrap().to_f64(), 0.0);
    assert_eq!(calc.register_value(r5), Ok(num(0.0)));
    assert_eq!(calc.index_value(), num(0.0));
    assert_eq!(calc.register_by_number(66), Err(Error::ImproperRegister));
}

/// Redimensioning keeps the values in the order they are stored, pp. 142-143. Only a
/// number can be stored in every element at this step, so the values here are all 7 and
/// the zeros that growing adds show up at the end.
#[test]
fn redimension_keeps_row_order() {
    let mut calc = with_a(2, 3);
    calc.press_keys("7 STO CHS sqrt").unwrap();
    let (seven, zero) = (seven(), Real::ZERO);
    assert_eq!(calc.matrix(MatrixName::A).elements(), [seven; 6]);

    // 2×3 to 2×2: the last two values are lost.
    calc.press_keys(&dim_keys(2, 2, "sqrt")).unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (2, 2));
    assert_eq!(calc.matrix(MatrixName::A).elements(), [seven; 4]);

    // 2×2 back to 2×3, and on to 2×4: zeros come in at the end.
    calc.press_keys(&dim_keys(2, 3, "sqrt")).unwrap();
    assert_eq!(
        calc.matrix(MatrixName::A).elements(),
        [seven, seven, seven, seven, zero, zero]
    );
    calc.press_keys(&dim_keys(2, 4, "sqrt")).unwrap();
    assert_eq!(
        calc.matrix(MatrixName::A).elements(),
        [seven, seven, seven, seven, zero, zero, zero, zero]
    );

    // The same 8 values as 4×2; then 3×1 keeps the first three.
    calc.press_keys(&dim_keys(4, 2, "sqrt")).unwrap();
    assert_eq!(calc.matrix(MatrixName::A).len(), 8);
    assert_eq!(calc.matrix(MatrixName::A).get(2, 2), Some(seven));
    assert_eq!(calc.matrix(MatrixName::A).get(3, 1), Some(zero));
    calc.press_keys(&dim_keys(3, 1, "sqrt")).unwrap();
    assert_eq!(calc.matrix(MatrixName::A).elements(), [seven; 3]);

    // A 0 as either count gives 0×0 (p. 143).
    calc.press_keys(&dim_keys(0, 5, "sqrt")).unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
    assert!(calc.matrix(MatrixName::A).is_empty());
    calc.press_keys(&dim_keys(2, 3, "sqrt")).unwrap();
    calc.press_keys(&dim_keys(2, 0, "sqrt")).unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
}

/// The diagrams of pp. 142-143 with distinct values. The values are put in by editing the
/// saved state, because storing single elements is not implemented yet.
#[cfg(feature = "serde")]
#[test]
fn redimension_diagrams_with_distinct_values() {
    fn with_values(values: &[u32]) -> Calculator {
        let calc = with_a(2, 3);
        let mut state = serde_json::to_value(&calc).unwrap();
        let elements: Vec<_> = values
            .iter()
            .map(|&v| serde_json::to_value(Real::from_scaled(false, v.into(), 0)).unwrap())
            .collect();
        state["matrices"]["matrices"][0]["elements"] = elements.into();
        serde_json::from_value(state).unwrap()
    }
    let values = |calc: &Calculator| -> Vec<f64> {
        calc.matrix(MatrixName::A)
            .elements()
            .iter()
            .map(|e| e.to_f64())
            .collect()
    };
    let start = [1, 2, 3, 4, 5, 6];
    // 2×3 to 2×2: 5 and 6 are lost.
    let mut calc = with_values(&start);
    calc.press_keys(&dim_keys(2, 2, "sqrt")).unwrap();
    assert_eq!(values(&calc), [1.0, 2.0, 3.0, 4.0]);
    // 2×3 to 2×4: the values keep their order and two zeros are added.
    let mut calc = with_values(&start);
    calc.press_keys(&dim_keys(2, 4, "sqrt")).unwrap();
    assert_eq!(values(&calc), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 0.0, 0.0]);
    // Row order, not column order: 2×3 becomes 3×2 with the same sequence.
    let mut calc = with_values(&start);
    calc.press_keys(&dim_keys(3, 2, "sqrt")).unwrap();
    assert_eq!(values(&calc), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(
        calc.matrix(MatrixName::A).get(2, 1),
        Some(Real::from_scaled(false, 3, 0))
    );
}

/// DIM takes the integer part of |Y| and |X|, and either value 0 gives 0×0.
#[test]
fn dimension_arguments() {
    let mut calc = Calculator::new();
    calc.press_keys("2 . 9 ENTER 3 . 7 f SIN sqrt").unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (2, 3));
    // Signs are ignored.
    calc.press_keys("2 CHS ENTER 4 CHS f SIN ex").unwrap();
    assert_eq!(dims(&calc, MatrixName::B), (2, 4));
    // Less than 1 is 0, so the matrix is 0×0.
    calc.press_keys("0 . 9 ENTER 4 f SIN sqrt").unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
    // A count too large for the pool is Error 10, even for 11 digits.
    calc.press_keys("1 EEX 1 1 ENTER 2").unwrap();
    assert_fails(&mut calc, "f SIN sqrt", 10);
    // Next to a 0 it is 0×0.
    calc.press_keys("0 ENTER 1 EEX 1 1 f SIN sqrt").unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
    // The stack is unchanged by DIM.
    let mut calc = Calculator::new();
    calc.press_keys("9 ENTER 8 ENTER 3 ENTER 2 f SIN 10x")
        .unwrap();
    assert_stack(&calc, [2.0, 3.0, 8.0, 9.0]);
    assert_eq!(dims(&calc, MatrixName::C), (3, 2));
    // DIM with a descriptor in X or Y is Error 1.
    calc.press_keys("RCL CHS sqrt").unwrap();
    assert_fails(&mut calc, "f SIN ex", 1);
    calc.press_keys("x<>y").unwrap();
    assert_fails(&mut calc, "f SIN ex", 1);
}

/// MATRIX 0 clears all matrices (p. 143) and MATRIX 1 stores 1 in R0 and R1.
#[test]
fn matrix_0_and_matrix_1() {
    let mut calc = Calculator::new();
    calc.press_keys(&dim_keys(1, 5, "ex")).unwrap();
    calc.press_keys(&dim_keys(2, 2, "yx")).unwrap();
    assert_eq!(calc.matrix(MatrixName::B).len(), 5);
    calc.press_keys("f EEX 10x").unwrap();
    assert_display(&mut calc, "8 . 2 4 9 6 f CHS 0", "8.2496");
    for name in MatrixName::ALL {
        assert_eq!(dims(&calc, name), (0, 0), "{name}");
    }
    // The stack and the result matrix are unchanged, and the pool is free again.
    assert_eq!(calc.result_matrix(), MatrixName::C);
    assert_display(&mut calc, "g RCL", "19 46 0-0");

    // MATRIX 1: R0 = R1 = 1; the stack and the other registers are unchanged.
    calc.press_keys("7 STO 0 8 STO 1 9 STO 2").unwrap();
    let before = stack(&calc);
    assert_display(&mut calc, "f CHS 1", "9.0000");
    assert_eq!(stack(&calc), before);
    assert_eq!(common::reg(&calc, 0, false), 1.0);
    assert_eq!(common::reg(&calc, 1, false), 1.0);
    assert_eq!(common::reg(&calc, 2, false), 9.0);
    // It replaces a descriptor in R0 too.
    calc.press_keys("RCL CHS sqrt STO 0 f CHS 1").unwrap();
    assert_eq!(calc.register_value(Reg::numbered(0).unwrap()), Ok(num(1.0)));
}

/// MATRIX 2 to 9 are matrix operations that arrive in later steps; until then they are
/// Error 1.
#[test]
fn matrix_2_to_9_are_error_1_for_now() {
    for n in 2..=9 {
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt").unwrap();
        assert_fails(&mut calc, &format!("f CHS {n}"), 1);
        calc.press_keys("5").unwrap();
        assert_fails(&mut calc, &format!("f CHS {n}"), 1);
    }
}

/// Copying A into B, p. 150, and storing a number in every element, p. 147.
#[test]
fn copy_and_fill() {
    let mut calc = with_a(2, 3);
    assert_display(&mut calc, "RCL CHS sqrt", "A     2   3");
    // STO MATRIX B redimensions B and copies A; the descriptor stays in X.
    assert_display(&mut calc, "STO CHS ex", "A     2   3");
    assert_eq!(dims(&calc, MatrixName::B), (2, 3));
    assert_display(&mut calc, "RCL CHS ex", "b     2   3");

    // A number in X goes into every element (p. 147), and the stack does not change.
    let mut calc = with_a(2, 3);
    calc.press_keys("1 ENTER 2 ENTER 5").unwrap();
    assert_display(&mut calc, "STO CHS sqrt", "5.0000");
    assert_stack(&calc, [5.0, 2.0, 1.0, 3.0]);
    let five = Real::from_scaled(false, 5, 0);
    assert_eq!(calc.matrix(MatrixName::A).elements(), [five; 6]);
    // The copy of a filled matrix has the same values and need not be dimensioned.
    calc.press_keys("RCL CHS sqrt STO CHS 10x").unwrap();
    assert_eq!(dims(&calc, MatrixName::C), (2, 3));
    assert_eq!(calc.matrix(MatrixName::C).elements(), [five; 6]);
    // Copying onto itself changes nothing; filling a 0×0 matrix does nothing.
    calc.press_keys("STO CHS sqrt").unwrap();
    assert_eq!(calc.matrix(MatrixName::A).elements(), [five; 6]);
    calc.press_keys("9 STO CHS 1/x").unwrap();
    assert!(calc.matrix(MatrixName::E).is_empty());
    // Copying a smaller matrix over a larger one shrinks it.
    calc.press_keys(&dim_keys(1, 2, "yx")).unwrap();
    calc.press_keys("RCL CHS yx STO CHS 10x").unwrap();
    assert_eq!(dims(&calc, MatrixName::C), (1, 2));
    assert_eq!(calc.matrix(MatrixName::C).elements(), [Real::ZERO; 2]);
}

/// Copying needs room for the new elements (p. 148): Error 10 and nothing changes.
#[test]
fn copy_needs_room() {
    // 46 registers are free at power-up; copying 30 elements next to 16 do not fit.
    let mut calc = with_a(30, 1);
    calc.press_keys(&dim_keys(16, 1, "ex")).unwrap();
    calc.press_keys("RCL CHS sqrt").unwrap();
    assert_fails(&mut calc, "STO CHS ex", 10);
    assert_eq!(dims(&calc, MatrixName::B), (16, 1));
    // The pool is full now, but a copy that shrinks A still works.
    calc.press_keys("RCL CHS ex STO CHS sqrt").unwrap();
    assert_eq!(dims(&calc, MatrixName::A), (16, 1));
}

/// RESULT, STO RESULT and RCL RESULT, p. 148.
#[test]
fn result_matrix() {
    let mut calc = Calculator::new();
    // Matrix A is the result matrix at reset (p. 148, footnote).
    assert_eq!(calc.result_matrix(), MatrixName::A);
    assert_display(&mut calc, "RCL f EEX", "A     0   0");

    // f RESULT C designates C and leaves the stack alone.
    let mut calc = Calculator::new();
    calc.press_keys(&dim_keys(2, 3, "10x")).unwrap();
    assert_display(&mut calc, "f EEX 10x", "3.0000");
    assert_eq!(calc.result_matrix(), MatrixName::C);
    assert_stack(&calc, [3.0, 2.0, 0.0, 0.0]);
    // RCL RESULT puts the descriptor of the result matrix in X and lifts the stack.
    assert_display(&mut calc, "RCL f EEX", "C     2   3");
    assert_eq!(stack(&calc), [C, num(3.0), num(2.0), num(0.0)]);
    // The abbreviated form without the f, as in the Handbook.
    assert_display(&mut calc, "RCL EEX", "C     2   3");
    // STO RESULT designates the matrix whose descriptor is in X.
    calc.press_keys("RCL CHS ex").unwrap();
    assert_display(&mut calc, "STO f EEX", "b     0   0");
    assert_eq!(calc.result_matrix(), MatrixName::B);
    calc.press_keys("RCL CHS yx").unwrap();
    assert_display(&mut calc, "STO EEX", "d     0   0");
    assert_eq!(calc.result_matrix(), MatrixName::D);
    // A number in X is Error 11 (Appendix A, p. 208) and the result matrix stays.
    calc.press_keys("5").unwrap();
    assert_fails(&mut calc, "STO EEX", 11);
    assert_eq!(calc.result_matrix(), MatrixName::D);
    // MATRIX 0 leaves the designation alone.
    calc.press_keys("f CHS 0").unwrap();
    assert_eq!(calc.result_matrix(), MatrixName::D);
}

/// Descriptors move like numbers through the stack and the storage registers, p. 147.
#[test]
fn descriptors_move_through_the_stack_and_registers() {
    let mut calc = with_a(2, 2);
    calc.press_keys(&dim_keys(1, 3, "ex")).unwrap();
    calc.press_keys(&dim_keys(2, 4, "10x")).unwrap();
    // T = 7, Z = 8, Y = 9, X = 6.
    calc.press_keys("7 ENTER 8 ENTER 9 ENTER 6").unwrap();
    assert_eq!(stack(&calc), [num(6.0), num(9.0), num(8.0), num(7.0)]);
    // RCL pushes, each descriptor lifting the stack like a number.
    calc.press_keys("RCL CHS sqrt").unwrap();
    assert_eq!(stack(&calc), [A, num(6.0), num(9.0), num(8.0)]);
    calc.press_keys("RCL CHS ex RCL CHS 10x").unwrap();
    assert_eq!(stack(&calc), [C, B, A, num(6.0)]);
    // x<>y, R↓ and R↑ move them.
    calc.press_keys("x<>y").unwrap();
    assert_eq!(stack(&calc), [B, C, A, num(6.0)]);
    calc.press_keys("RDN").unwrap();
    assert_eq!(stack(&calc), [C, A, num(6.0), B]);
    calc.press_keys("g RDN").unwrap();
    assert_eq!(stack(&calc), [B, C, A, num(6.0)]);
    // ENTER copies a descriptor, and the next number overwrites X.
    calc.press_keys("ENTER").unwrap();
    assert_eq!(stack(&calc), [B, B, C, A]);
    calc.press_keys("7").unwrap();
    assert_eq!(stack(&calc), [num(7.0), B, C, A]);
    // CLx and ← put the number 0 in X.
    calc.press_keys("RCL CHS sqrt g BSP").unwrap();
    assert_eq!(calc.x_value(), num(0.0));
    calc.press_keys("RCL CHS sqrt BSP").unwrap();
    assert_eq!(calc.x_value(), num(0.0));

    // STO and RCL with data registers and I.
    calc.press_keys("RCL CHS ex STO 3 STO TAN STO . 2 RCL CHS yx")
        .unwrap();
    assert_eq!(calc.register_value(Reg::numbered(3).unwrap()), Ok(B));
    assert_eq!(calc.register_value(Reg::dotted(2).unwrap()), Ok(B));
    assert_eq!(calc.index_value(), B);
    calc.press_keys("RCL 3").unwrap();
    assert_eq!(calc.x_value(), B);
    calc.press_keys("RCL . 2").unwrap();
    assert_eq!(calc.x_value(), B);
    calc.press_keys("RCL TAN").unwrap();
    assert_eq!(calc.x_value(), B);
    // x<> exchanges a descriptor and a number.
    calc.press_keys("9 f 4 3").unwrap();
    assert_eq!(calc.x_value(), B);
    assert_eq!(calc.register_value(Reg::numbered(3).unwrap()), Ok(num(9.0)));
    // CLEAR REG sets descriptors in registers and in I to the number 0.
    calc.press_keys("STO 4").unwrap();
    assert_eq!(calc.register_value(Reg::numbered(4).unwrap()), Ok(B));
    calc.press_keys("f x<>y").unwrap();
    assert_eq!(calc.register_value(Reg::numbered(4).unwrap()), Ok(num(0.0)));
    assert_eq!(calc.index_value(), num(0.0));
}

/// Recalling or storing descriptors leaves LASTx alone (p. 175).
#[test]
fn recalling_and_storing_descriptors_leaves_lastx() {
    let mut calc = with_a(2, 2);
    calc.press_keys("5 g sqrt").unwrap();
    assert_eq!(calc.last_x().to_f64(), 5.0);
    calc.press_keys("RCL CHS sqrt STO 1 x<>y RCL 1 ENTER STO CHS ex")
        .unwrap();
    assert_eq!(calc.last_x_value(), num(5.0));
}

/// A descriptor in LASTx comes back with LSTx. No operation puts one there before the
/// matrix operations of step 2, so the state is edited.
#[cfg(feature = "serde")]
#[test]
fn lstx_recalls_a_descriptor() {
    let calc = with_a(2, 2);
    let mut state = serde_json::to_value(&calc).unwrap();
    state["stack"]["last_x"] = serde_json::json!("A");
    let mut calc: Calculator = serde_json::from_value(state).unwrap();
    assert_eq!(calc.last_x_value(), A);
    assert_eq!(calc.last_x().to_f64(), 0.0);
    assert_display(&mut calc, "g ENTER", "A     2   2");
    assert_eq!(calc.x_value(), A);
    // LSTx lifts the stack like any recall, and a function on it is Error 1.
    assert_eq!(calc.y_value(), num(2.0));
    assert_fails(&mut calc, "g sqrt", 1);
}

/// Stack lift (p. 175 and Appendix B): the matrix instructions enable it; ENTER disables.
#[test]
fn stack_lift_with_matrix_instructions() {
    // ENTER disables lift, so 3 overwrites X; DIM enables it, so 7 lifts.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 2 ENTER 3 f SIN sqrt 7").unwrap();
    assert_stack(&calc, [7.0, 3.0, 2.0, 5.0]);
    // The same for MATRIX 1.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER f CHS 1 7").unwrap();
    assert_stack(&calc, [7.0, 5.0, 5.0, 0.0]);
    // STO MATRIX leaves the stack alone and enables lift, like STO.
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER RCL CHS sqrt ENTER").unwrap();
    assert_eq!(stack(&calc), [A, A, num(5.0), num(0.0)]);
    calc.press_keys("STO CHS ex").unwrap();
    assert_eq!(stack(&calc), [A, A, num(5.0), num(0.0)]);
    calc.press_keys("7").unwrap();
    assert_eq!(stack(&calc), [num(7.0), A, A, num(5.0)]);
    // RCL DIM pushes twice.
    let mut calc = with_a(2, 3);
    calc.press_keys("9 RCL SIN sqrt").unwrap();
    assert_stack(&calc, [3.0, 2.0, 9.0, 3.0]);
}

/// The descriptor tests, p. 174, in a program: x=0 is false and TEST 0 (x≠0) is true for a
/// descriptor, and TEST 5 and 6 compare the descriptors themselves.
#[test]
fn descriptor_tests_in_a_program() {
    let mut calc = with_a(2, 2);
    key_in_program(
        &mut calc,
        &[
            // LBL A: x=0 on a descriptor is false, so GTO 1 is skipped.
            ("f SST sqrt", "42,21,11"),
            ("RCL f CHS sqrt", "45,16,11"),
            ("g *", "43 20"),
            ("GTO 1", "22  1"),
            // TEST 0 (x≠0) is true: the next line runs and branches to label 2.
            ("g - 0", "43,30, 0"),
            ("GTO 2", "22  2"),
            ("f SST 1", "42,21, 1"),
            ("1", "1"),
            ("g GSB", "43 32"),
            ("f SST 2", "42,21, 2"),
            ("2", "2"),
            ("g GSB", "43 32"),
            // LBL B: two equal descriptors; x≠y is false, x=y is true.
            ("f SST ex", "42,21,12"),
            ("RCL f CHS sqrt", "45,16,11"),
            ("ENTER", "36"),
            ("g - 6", "43,30, 6"),
            ("GTO 3", "22  3"),
            ("g - 5", "43,30, 5"),
            ("GTO 4", "22  4"),
            ("f SST 3", "42,21, 3"),
            ("3", "3"),
            ("g GSB", "43 32"),
            ("f SST 4", "42,21, 4"),
            ("4", "4"),
            ("g GSB", "43 32"),
            // LBL C: different descriptors; x=y is false, x≠y is true.
            ("f SST 10x", "42,21,13"),
            ("RCL f CHS ex", "45,16,12"),
            ("RCL f CHS sqrt", "45,16,11"),
            ("g - 5", "43,30, 5"),
            ("GTO 5", "22  5"),
            ("g - 6", "43,30, 6"),
            ("GTO 6", "22  6"),
            ("f SST 5", "42,21, 5"),
            ("5", "5"),
            ("g GSB", "43 32"),
            ("f SST 6", "42,21, 6"),
            ("6", "6"),
            ("g GSB", "43 32"),
            // LBL D: a descriptor against a number: never equal.
            ("f SST yx", "42,21,14"),
            ("RCL f CHS sqrt", "45,16,11"),
            ("7", "7"),
            ("g - 5", "43,30, 5"),
            ("GTO 7", "22  7"),
            ("g - 6", "43,30, 6"),
            ("GTO 8", "22  8"),
            ("f SST 7", "42,21, 7"),
            ("7", "7"),
            ("g GSB", "43 32"),
            ("f SST 8", "42,21, 8"),
            ("8", "8"),
            ("g GSB", "43 32"),
        ],
    );
    let result_of = |calc: &mut Calculator, label: &str| -> f64 {
        calc.press_keys(label).unwrap();
        assert_eq!(calc.run_state(), RunState::Running, "{label}");
        run_to_stop(calc);
        calc.x().to_f64()
    };
    // x=0 false (skips GTO 1) and TEST 0 true (runs GTO 2): the program ends with 2.
    assert_eq!(result_of(&mut calc, "f sqrt"), 2.0);
    // Same descriptor twice: x≠y false skips GTO 3, x=y true runs GTO 4.
    assert_eq!(result_of(&mut calc, "f ex"), 4.0);
    // Different descriptors: x=y false skips GTO 5, x≠y true runs GTO 6.
    assert_eq!(result_of(&mut calc, "f 10x"), 6.0);
    // A descriptor and a number differ: x=y false, x≠y true.
    assert_eq!(result_of(&mut calc, "f yx"), 8.0);
}

/// Every other test with a descriptor in a register it compares is Error 1 (p. 174).
#[test]
fn other_tests_with_descriptors_are_error_1() {
    // In Run mode a test is only executed from a program, so each runs as a one-line
    // program. The tests against 0 look at X, the others at X and Y.
    // Each test with its keys, name, listing, whether it compares with Y, and whether it
    // holds for X = 5 (it decides whether the line after it runs).
    let tests = [
        ("g /", "x≤y", "43 10", true),
        ("g - 1", "x>0", "43,30, 1", false),
        ("g - 2", "x<0", "43,30, 2", false),
        ("g - 3", "x≥0", "43,30, 3", false),
        ("g - 4", "x≤0", "43,30, 4", false),
        ("g - 7", "x>y", "43,30, 7", true),
        ("g - 8", "x<y", "43,30, 8", true),
        ("g - 9", "x≥y", "43,30, 9", true),
    ];
    for (keys, name, listing, compares_y) in tests {
        // The descriptor in X and a number in Y.
        let mut calc = with_a(2, 2);
        calc.press_keys("5 RCL CHS sqrt").unwrap();
        key_in_program(&mut calc, &[(keys, listing)]);
        let before = snapshot(&calc);
        run_program(&mut calc);
        assert_eq!(calc.display().text, "Error 1", "{name}, descriptor in X");
        assert_eq!(snapshot(&calc), before, "{name}");
        // The descriptor in Y and 5 in X: only the tests that compare with Y fail. The
        // others see X = 5 alone and, when they hold, run the line that follows (9).
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt 5").unwrap();
        key_in_program(&mut calc, &[(keys, listing), ("9", "9")]);
        run_program(&mut calc);
        let holds = matches!(name, "x>0" | "x≥0");
        let want = match (compares_y, holds) {
            (true, _) => "Error 1",
            (false, true) => "9.0000",
            (false, false) => "5.0000",
        };
        assert_eq!(calc.display().text, want, "{name}, descriptor in Y");
    }
}

/// Operations that are not matrix operations meet a descriptor: Error 1 and nothing
/// changes (Appendix A, p. 206). The operations that become matrix operations in later
/// steps give Error 1 for now.
#[test]
fn functions_with_a_descriptor_are_error_1() {
    // With the descriptor of A in X and a number in Y.
    let of_x = [
        "sqrt",
        "g sqrt",
        "ex",
        "g ex",
        "10x",
        "g 10x",
        "1/x",
        "CHS",
        "g CHS",
        "g STO",
        "f STO",
        "g x<>y",
        "SIN",
        "COS",
        "TAN",
        "g SIN",
        "g COS",
        "g TAN",
        "f GTO SIN",
        "g GTO COS",
        "f 0",
        "f 2",
        "g 2",
        "f 3",
        "g 3",
        "f 1",
        "g 1",
        "STO + 1",
        "STO - 1",
        "STO * 1",
        "STO / 1",
        "RCL + 1",
        "RCL - 1",
        "RCL * 1",
        "RCL / 1",
        "STO ENTER",
        "f SIN COS",
        "f CHS 2",
        "S+",
        "g S+",
        "f TAN",
        "f -",
    ];
    for keys in of_x {
        let mut calc = with_a(2, 2);
        calc.press_keys("5 RCL CHS sqrt").unwrap();
        assert_fails(&mut calc, keys, 1);
    }
    // The functions of Y and X, with a descriptor in Y or in both.
    let of_y_and_x = [
        "+", "-", "*", "/", "yx", "f +", "g +", "g yx", "g 1/x", "f 1", "g 1", "S+", "g S+",
    ];
    for keys in of_y_and_x {
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt 5").unwrap();
        assert_fails(&mut calc, keys, 1);
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt RCL CHS ex").unwrap();
        assert_fails(&mut calc, keys, 1);
    }
    // The statistics functions use R2 to R7 as numbers.
    let mut calc = with_a(2, 2);
    calc.press_keys("RCL CHS sqrt STO 3 5 ENTER 6").unwrap();
    for keys in ["S+", "g S+", "g 0", "g .", "f S+", "f ."] {
        assert_fails(&mut calc, keys, 1);
    }
    // CLEAR Σ uses no register as a number, so it works and clears R3.
    calc.press_keys("f GSB").unwrap();
    assert_eq!(calc.register_value(Reg::numbered(3).unwrap()), Ok(num(0.0)));
    assert_eq!(calc.x_value(), num(0.0));
}

/// Register arithmetic, ISG, DSE and the index register meet a descriptor (Appendix A).
#[test]
fn registers_holding_descriptors_are_error_1() {
    // R1 holds a descriptor; X is a number.
    let mut calc = with_a(2, 2);
    calc.press_keys("RCL CHS sqrt STO 1 STO . 3 5").unwrap();
    for keys in [
        "STO + 1", "STO - 1", "STO * 1", "STO / 1", "RCL + 1", "RCL - 1", "RCL * 1", "RCL / 1",
        "f 5 1", "f 6 1", "f 6 . 3",
    ] {
        assert_fails(&mut calc, keys, 1);
    }

    // I holds a descriptor: everything that reads I as a number is Error 1.
    let mut calc = with_a(2, 2);
    calc.press_keys("RCL CHS sqrt STO TAN 5").unwrap();
    for keys in [
        "f 7 TAN",   // FIX I
        "f 8 TAN",   // SCI I
        "f 9 TAN",   // ENG I
        "g 4 TAN",   // SF I
        "g 5 TAN",   // CF I
        "g 6 TAN",   // F? I
        "f 5 TAN",   // DSE I
        "f 6 TAN",   // ISG I
        "STO + TAN", // STO + I
        "RCL * TAN", // RCL × I
    ] {
        assert_fails(&mut calc, keys, 1);
    }
    // (i), GTO I and GSB I use the descriptor itself (step 1b), so they are not Error 1:
    // R0 and R1 are 0, which is no element of A (Error 3), and there is no label A.
    for keys in ["STO COS", "RCL COS", "STO + COS", "f 4 COS", "f 6 COS"] {
        assert_fails(&mut calc, keys, 3);
    }
    for keys in ["GTO TAN", "GSB TAN"] {
        assert_fails(&mut calc, keys, 4);
    }
    // I itself can be stored, recalled and exchanged.
    calc.press_keys("RCL TAN").unwrap();
    assert_eq!(calc.x_value(), A);
    calc.press_keys("7 f 4 TAN").unwrap();
    assert_eq!(calc.x_value(), A);
    assert_eq!(calc.index_value(), num(7.0));
    assert_eq!(calc.index_register().to_f64(), 7.0);
}

/// An error inside a running program stops it on the failing line.
#[test]
fn errors_in_running_programs() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SST sqrt", "42,21,11"),
            ("RCL f CHS sqrt", "45,16,11"),
            ("sqrt", "11"),
            ("9", "9"),
        ],
    );
    calc.press_keys("f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "Error 1");
    assert_eq!(calc.current_line(), 3);
    assert_eq!(calc.x_value(), A);

    // DIM that needs too much memory stops the program with Error 10.
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SST sqrt", "42,21,11"),
            ("5", "5"),
            ("0", "0"),
            ("ENTER", "36"),
            ("2", "2"),
            ("f SIN sqrt", "42,23,11"),
            ("9", "9"),
        ],
    );
    calc.press_keys("f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "Error 10");
    assert_eq!(calc.current_line(), 6);
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
}

/// MEM counts matrix elements (pp. 140, 215 and 218): one register each.
#[test]
fn mem_counts_matrix_elements() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "g RCL", "19 46 0-0");
    calc.press_keys("2 ENTER 3 f SIN sqrt").unwrap();
    assert_display(&mut calc, "g RCL", "19 40 0-0");
    let status = calc.memory_status();
    assert_eq!(
        (status.highest_data_register, status.uncommitted_registers),
        (19, 40)
    );
    // Another matrix, and a program line next to them.
    calc.press_keys("4 ENTER 4 f SIN ex").unwrap();
    assert_display(&mut calc, "g RCL", "19 24 0-0");
    calc.press_keys("g R/S 1").unwrap();
    assert_display(&mut calc, "g RCL", "19 23 1-6");
    calc.press_keys("g R/S").unwrap();
    // MATRIX 0 gives the registers back.
    calc.press_keys("f CHS 0").unwrap();
    assert_display(&mut calc, "g RCL", "19 45 1-6");
    // 64 elements need dd = 1.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    assert_display(&mut calc, "g RCL", "1 64 0-0");
    calc.press_keys("8 ENTER 8 f SIN sqrt").unwrap();
    assert_display(&mut calc, "g RCL", "1 0 0-0");
}

/// Error 10 when the elements do not fit in the pool, pp. 141 and 148: DIM changes
/// nothing.
#[test]
fn dim_error_10_when_the_pool_is_full() {
    // Power-up: 46 registers are free. 46 elements fit, 47 do not.
    let mut calc = Calculator::new();
    assert_dim_fails(&mut calc, 47, 1, "sqrt");
    assert_dim_fails(&mut calc, 7, 7, "sqrt");
    assert_dim_fails(&mut calc, 1, 65, "sqrt");
    calc.press_keys(&dim_keys(46, 1, "sqrt")).unwrap();
    assert_eq!(calc.matrix(MatrixName::A).len(), 46);
    // Nothing is free now, so B cannot take an element...
    assert_dim_fails(&mut calc, 1, 1, "ex");
    // ...but A can change shape, shrink, and grow again into what it freed.
    calc.press_keys(&dim_keys(2, 23, "sqrt")).unwrap();
    calc.press_keys(&dim_keys(10, 1, "sqrt")).unwrap();
    calc.press_keys(&dim_keys(1, 10, "ex")).unwrap();
    calc.press_keys(&dim_keys(36, 1, "sqrt")).unwrap();
    assert_dim_fails(&mut calc, 37, 1, "sqrt");
    assert_eq!(dims(&calc, MatrixName::A), (36, 1));
    assert_eq!(dims(&calc, MatrixName::B), (1, 10));

    // Data registers share the pool: dd = 1 frees 64, so 8×8 fits.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    assert_dim_fails(&mut calc, 9, 8, "sqrt");
    calc.press_keys(&dim_keys(8, 8, "sqrt")).unwrap();
    assert_eq!(calc.matrix(MatrixName::A).len(), 64);
    // At most 64 elements in all, whatever the split.
    assert_dim_fails(&mut calc, 1, 1, "10x");
    calc.press_keys(&dim_keys(1, 4, "sqrt")).unwrap();
    calc.press_keys(&dim_keys(15, 4, "10x")).unwrap();
    assert_dim_fails(&mut calc, 1, 1, "yx");
    assert_dim_fails(&mut calc, 61, 1, "ex");
    calc.press_keys(&dim_keys(60, 1, "ex")).unwrap();
}

/// Error 10 next to a program and next to the complex stack (Appendix C, p. 218).
#[test]
fn dim_error_10_next_to_a_program_and_the_complex_stack() {
    // dd = 1 leaves 64 registers; one program line takes one of them.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS g R/S 1 g R/S").unwrap();
    assert_display(&mut calc, "g RCL", "1 63 1-6");
    assert_dim_fails(&mut calc, 8, 8, "sqrt");
    calc.press_keys(&dim_keys(63, 1, "sqrt")).unwrap();
    assert_display(&mut calc, "g RCL", "1 0 1-6");
    // Seven more bytes would need another register: the line does not fit (Error 4, p. 87).
    calc.press_keys("g R/S").unwrap();
    for _ in 0..6 {
        calc.press_keys("1").unwrap();
        assert!(
            calc.display().text.starts_with("0"),
            "{}",
            calc.display().text
        );
    }
    calc.press_keys("1").unwrap();
    assert_eq!(calc.display().text, "Error 4");
    calc.press_keys("ON g R/S").unwrap();
    assert_eq!(calc.program_lines().len(), 7);

    // The complex stack takes 5 registers: 59 are left with dd = 1.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS g 4 8").unwrap();
    assert!(calc.is_complex_mode());
    assert_dim_fails(&mut calc, 60, 1, "sqrt");
    calc.press_keys(&dim_keys(59, 1, "sqrt")).unwrap();
    assert_display(&mut calc, "g RCL", "1 0 0-0");

    // The same, the other way round: matrices first, then complex mode needs 5 free.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    calc.press_keys(&dim_keys(60, 1, "sqrt")).unwrap();
    assert_fails(&mut calc, "g 4 8", 10);
    assert!(!calc.is_complex_mode());
    assert_fails(&mut calc, "f TAN", 10);
    assert_fails(&mut calc, "f -", 10);
    calc.press_keys(&dim_keys(59, 1, "sqrt")).unwrap();
    calc.press_keys("g 4 8").unwrap();
    assert!(calc.is_complex_mode());

    // A program that does not fit next to the matrices cannot be loaded.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    calc.press_keys(&dim_keys(63, 1, "sqrt")).unwrap();
    assert!(
        calc.load_program("001- 1\n002- 2\n003- 3\n004- 4\n")
            .is_ok()
    );
    assert!(
        calc.load_program(&"1\n".repeat(8)).is_err(),
        "8 bytes need 2 registers and only 1 is free"
    );
    assert_eq!(calc.program_lines().len(), 4);
}

/// DIM (i) cannot take registers the matrices use (Appendix C, p. 215).
#[test]
fn dim_registers_next_to_matrices() {
    // A 6×6 matrix takes 36 registers, so dd can go up to 1 + 28 = 29.
    let mut calc = with_a(6, 6);
    calc.press_keys("2 9").unwrap();
    assert_display(&mut calc, "f SIN COS", "29.0000");
    assert_eq!(calc.highest_register(), 29);
    assert_display(&mut calc, "g RCL", "29 0 0-0");
    calc.press_keys("3 0").unwrap();
    assert_fails(&mut calc, "f SIN COS", 10);
    assert_eq!(calc.highest_register(), 29);
    // Giving registers back lets the matrix grow.
    calc.press_keys("1 f SIN COS").unwrap();
    calc.press_keys(&dim_keys(8, 8, "sqrt")).unwrap();
    assert_eq!(calc.matrix(MatrixName::A).len(), 64);
}

/// Every matrix instruction can be keyed in as a program line, is listed with the keycodes
/// of the Handbook (Appendix C and the programs of the Advanced Functions Handbook), takes
/// the bytes of p. 218 and runs.
#[test]
fn matrix_instructions_in_programs() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SIN sqrt", "42,23,11"),    // DIM A, 1 byte
            ("RCL f SIN ex", "45,23,12"),  // RCL DIM B, 1 byte
            ("RCL f CHS 10x", "45,16,13"), // RCL MATRIX C, 1 byte
            ("STO f CHS yx", "44,16,14"),  // STO MATRIX D, 2 bytes
            ("f EEX 1/x", "42,26,15"),     // RESULT E, 1 byte
            ("STO f EEX", "44 26"),        // STO RESULT, 1 byte
            ("RCL f EEX", "45 26"),        // RCL RESULT, 1 byte
            ("f CHS 0", "42,16, 0"),       // MATRIX 0, 2 bytes
            ("f CHS 1", "42,16, 1"),       // MATRIX 1, 2 bytes
            ("f CHS 9", "42,16, 9"),       // MATRIX 9, 2 bytes
        ],
    );
    // 14 bytes take 2 registers exactly.
    assert_display(&mut calc, "g RCL", "19 44 2-0");
    let text = calc.save_program();
    for line in [
        "001-42,23,11  # DIM A",
        "002-45,23,12  # RCL DIM B",
        "003-45,16,13  # RCL MATRIX C",
        "004-44,16,14  # STO MATRIX D",
        "005-42,26,15  # RESULT E",
        "006-   44 26  # STO RESULT",
        "007-   45 26  # RCL RESULT",
        "008-42,16, 0  # MATRIX 0",
        "009-42,16, 1  # MATRIX 1",
        "010-42,16, 9  # MATRIX 9",
    ] {
        assert!(text.contains(line), "{line:?} missing from\n{text}");
    }

    // The abbreviated key sequences record the same lines.
    let mut short = Calculator::new();
    short
        .press_keys(
            "g R/S f SIN sqrt RCL SIN ex RCL CHS 10x STO CHS yx f EEX 1/x STO EEX RCL EEX \
             f CHS 0 f CHS 1 f CHS 9 g R/S",
        )
        .unwrap();
    assert_eq!(short.save_program(), text);
}

/// A program that uses the matrix instructions, run to the end.
#[test]
fn a_program_with_matrix_instructions() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            // LBL A: dimension B 2×3, fill it with 7, designate it as the result matrix
            // and copy it into C.
            ("f SST sqrt", "42,21,11"),
            ("2", "2"),
            ("ENTER", "36"),
            ("3", "3"),
            ("f SIN ex", "42,23,12"),
            ("7", "7"),
            ("STO f CHS ex", "44,16,12"),
            ("f EEX ex", "42,26,12"),
            ("RCL f CHS ex", "45,16,12"),
            ("STO f CHS 10x", "44,16,13"),
            ("RCL f SIN 10x", "45,23,13"),
            ("RCL f EEX", "45 26"),
            ("g GSB", "43 32"),
        ],
    );
    calc.press_keys("f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(dims(&calc, MatrixName::B), (2, 3));
    assert_eq!(dims(&calc, MatrixName::C), (2, 3));
    assert_eq!(calc.matrix(MatrixName::C).elements(), [seven(); 6]);
    assert_eq!(calc.result_matrix(), MatrixName::B);
    // X is the result matrix B, Y and Z are the dimensions of C, T is the descriptor of B
    // that STO MATRIX C left in X when RCL DIM lifted the stack.
    assert_eq!(calc.display().text, "b     2   3");
    assert_eq!(stack(&calc), [B, num(3.0), num(2.0), B]);
}

/// The first example of Section 12 (pp. 138-140), as far as it needs no matrix elements:
/// dimensioning, the result matrix, descriptors in the stack, and clearing the matrices.
#[test]
fn section_12_introductory_example_dimensions() {
    let mut calc = Calculator::new();
    // 2 ENTER 2 f DIM A dimensions A to 2×2; 2 ENTER 1 f DIM B dimensions B to 2×1.
    assert_display(&mut calc, "2 ENTER 2 f SIN sqrt", "2.0000");
    assert_display(&mut calc, "2 ENTER 1 f SIN ex", "1.0000");
    // f RESULT C designates matrix C for the result.
    calc.press_keys("f EEX 10x").unwrap();
    assert_eq!(calc.result_matrix(), MatrixName::C);
    // RCL MATRIX B and RCL MATRIX A enter the descriptors, p. 140.
    assert_display(&mut calc, "RCL CHS ex", "b     2   1");
    assert_display(&mut calc, "RCL CHS sqrt", "A     2   2");
    assert_eq!(calc.y_value(), B);
    // f MATRIX 0 clears all matrices.
    calc.press_keys("f CHS 0").unwrap();
    assert_display(&mut calc, "RCL CHS sqrt", "A     0   0");
}

/// STO RESULT, RCL RESULT, MATRIX 0 and MATRIX 1 run inside a program.
#[test]
fn result_and_matrix_instructions_run_in_a_program() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SST sqrt", "42,21,11"),
            ("2", "2"),
            ("ENTER", "36"),
            ("2", "2"),
            ("f SIN 10x", "42,23,13"),
            ("RCL f CHS 10x", "45,16,13"),
            ("STO f EEX", "44 26"),
            ("9", "9"),
            ("STO 0", "44  0"),
            ("f CHS 1", "42,16, 1"),
            ("RCL f EEX", "45 26"),
            ("f CHS 0", "42,16, 0"),
            ("g GSB", "43 32"),
        ],
    );
    calc.press_keys("f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "C     0   0");
    assert_eq!(calc.result_matrix(), MatrixName::C);
    assert_eq!(calc.x_value(), C);
    assert_eq!(common::reg(&calc, 0, false), 1.0);
    assert_eq!(common::reg(&calc, 1, false), 1.0);
    for name in MatrixName::ALL {
        assert_eq!(dims(&calc, name), (0, 0), "{name}");
    }
    // STO RESULT with a number in X stops the program with Error 11.
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SST sqrt", "42,21,11"),
            ("5", "5"),
            ("STO f EEX", "44 26"),
        ],
    );
    calc.press_keys("f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "Error 11");
    assert_eq!(calc.current_line(), 3);
}

/// Matrices, descriptors and the result matrix survive serialization, and bad saved state
/// is rejected.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trip_and_checks() {
    let mut calc = with_a(2, 3);
    calc.press_keys("5 STO CHS sqrt").unwrap();
    calc.press_keys(&dim_keys(1, 2, "ex")).unwrap();
    calc.press_keys("RCL CHS ex STO 4 STO TAN f EEX 10x RCL CHS sqrt")
        .unwrap();
    let state = serde_json::to_value(&calc).unwrap();
    let back: Calculator = serde_json::from_value(state.clone()).unwrap();
    assert_eq!(back.x_value(), A);
    assert_eq!(back.index_value(), B);
    assert_eq!(back.register_value(Reg::numbered(4).unwrap()), Ok(B));
    assert_eq!(back.result_matrix(), MatrixName::C);
    assert_eq!(
        back.matrix(MatrixName::A).elements(),
        [Real::from_scaled(false, 5, 0); 6]
    );
    assert_eq!(back.display().text, "A     2   3");
    assert_eq!(back.memory_status(), calc.memory_status());

    let load = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut value = state.clone();
        edit(&mut value);
        serde_json::from_value::<Calculator>(value)
    };
    // The element count must be rows times columns.
    assert!(load(&|v| v["matrices"]["matrices"][0]["rows"] = 3.into()).is_err());
    assert!(load(&|v| v["matrices"]["matrices"][0]["elements"] = serde_json::json!([])).is_err());
    // Only the letters A to E are descriptors.
    assert!(load(&|v| v["stack"]["x"] = "F".into()).is_err());
    // Matrix elements count in the pool: 46 are free at dd = 19; A and B hold 8.
    let zero = serde_json::to_value(Real::ZERO).unwrap();
    let big_c = |len: usize| {
        let zero = zero.clone();
        move |v: &mut serde_json::Value| {
            let c = &mut v["matrices"]["matrices"][2];
            c["rows"] = len.into();
            c["cols"] = 1.into();
            c["elements"] = serde_json::Value::Array(vec![zero.clone(); len]);
        }
    };
    assert!(load(&big_c(38)).is_ok());
    assert!(load(&big_c(39)).is_err());
}

// ---------------------------------------------------------------------------------------
// Matrix elements (Owner's Handbook pp. 144-147, 173-177)
// ---------------------------------------------------------------------------------------

/// The elements of a matrix as `f64`.
fn elements(calc: &Calculator, name: MatrixName) -> Vec<f64> {
    calc.matrix(name)
        .elements()
        .iter()
        .map(|e| e.to_f64())
        .collect()
}

/// The row and column numbers in R0 and R1.
fn indices(calc: &Calculator) -> (f64, f64) {
    (reg(calc, 0, false), reg(calc, 1, false))
}

/// A calculator with matrix A 2×3 holding 1 to 6, which is the matrix of the Handbook
/// examples on pp. 144-147. USER mode is off and R0 and R1 are 1.
fn with_a_one_to_six() -> Calculator {
    let mut calc = with_a(2, 3);
    calc.press_keys("f CHS 1 f RCL").unwrap();
    for n in 1..=6 {
        calc.press_keys(&format!("{n} STO sqrt")).unwrap();
    }
    calc.press_keys("f RCL").unwrap();
    calc
}

/// Storing and recalling all elements of A in USER mode, pp. 144-145.
#[test]
fn store_and_recall_all_elements_in_user_mode() {
    let mut calc = with_a(2, 3);
    // f MATRIX 1 sets R0 and R1 to 1 and leaves the display alone.
    assert_display(&mut calc, "f CHS 1", "3.0000");
    assert_eq!(indices(&calc), (1.0, 1.0));
    calc.press_keys("f RCL").unwrap();
    assert!(calc.display().annunciators.user);
    // After each store the column, then the row, moves on: (1,2) (1,3) (2,1) (2,2) (2,3).
    let next = [
        (1.0, 2.0),
        (1.0, 3.0),
        (2.0, 1.0),
        (2.0, 2.0),
        (2.0, 3.0),
        (1.0, 1.0),
    ];
    for (n, at) in (1..=6).zip(next) {
        assert_display(&mut calc, &format!("{n} STO sqrt"), &format!("{n}.0000"));
        assert_eq!(indices(&calc), at, "after storing {n}");
    }
    assert_eq!(
        elements(&calc, MatrixName::A),
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
    // RCL A walks through the matrix again, from a11, and R0 and R1 return to 1.
    for (n, at) in (1..=6).zip(next) {
        assert_display(&mut calc, "RCL sqrt", &format!("{n}.0000"));
        assert_eq!(indices(&calc), at, "after recalling {n}");
    }
    // The six values are on the stack now (T lost the first two).
    assert_stack(&calc, [6.0, 5.0, 4.0, 3.0]);
    // f USER leaves USER mode and X alone.
    assert_display(&mut calc, "f RCL", "6.0000");
    assert!(!calc.display().annunciators.user);
}

/// Outside USER mode STO and RCL leave R0 and R1 alone, p. 146.
#[test]
fn changing_a23_through_r0_and_r1() {
    let mut calc = with_a_one_to_six();
    assert_display(&mut calc, "2 STO 0", "2.0000");
    assert_display(&mut calc, "3 STO 1", "3.0000");
    assert_display(&mut calc, "9", "9.");
    assert_display(&mut calc, "STO sqrt", "9.0000");
    assert_eq!(
        elements(&calc, MatrixName::A),
        [1.0, 2.0, 3.0, 4.0, 5.0, 9.0]
    );
    assert_eq!(indices(&calc), (2.0, 3.0));
    // RCL lifts the stack like any recall.
    assert_display(&mut calc, "1 ENTER RCL sqrt", "9.0000");
    assert_eq!(
        [calc.x().to_f64(), calc.y().to_f64(), calc.z().to_f64()],
        [9.0, 1.0, 9.0]
    );
    assert_eq!(indices(&calc), (2.0, 3.0));
    // The integer parts count.
    calc.press_keys("1 . 9 STO 0 2 . 9 9 STO 1 RCL sqrt")
        .unwrap();
    assert_eq!(calc.x().to_f64(), 2.0);
}

/// Recalling a21 with the stack, p. 147: row 2 in Y, column 1 in X.
#[test]
fn recalling_a21_with_the_stack() {
    let mut calc = with_a_one_to_six();
    assert_display(&mut calc, "2 ENTER 1", "1.");
    assert_display(&mut calc, "RCL g sqrt", "4.0000");
    // R0 and R1 are untouched, and so is USER mode's effect: it is off here anyway.
    assert_eq!(indices(&calc), (1.0, 1.0));
}

/// The stack diagrams of STO g and RCL g on p. 176, and LASTx.
#[test]
fn g_forms_move_the_stack_as_the_diagrams_say() {
    let mut calc = with_a_one_to_six();
    // RCL g A: T=5, Z=4, Y=row, X=col becomes T=5, Z=5, Y=4, X=value.
    calc.press_keys("5 ENTER 4 ENTER 2 ENTER 3").unwrap();
    assert_stack(&calc, [3.0, 2.0, 4.0, 5.0]);
    calc.press_keys("2 ENTER 3 +").unwrap();
    let last_x = calc.last_x_value();
    calc.press_keys("5 ENTER 4 ENTER 2 ENTER 3").unwrap();
    assert_display(&mut calc, "RCL g sqrt", "6.0000");
    assert_stack(&calc, [6.0, 4.0, 5.0, 5.0]);
    assert_eq!(calc.last_x_value(), last_x);
    // The result lifts the next number.
    calc.press_keys("7").unwrap();
    assert_stack(&calc, [7.0, 6.0, 4.0, 5.0]);

    // STO g A: T=4, Z=value, Y=row, X=col becomes T=4, Z=4, Y=4, X=value.
    calc.press_keys("STO 9 4 ENTER 9 ENTER 1 ENTER 2").unwrap();
    assert_stack(&calc, [2.0, 1.0, 9.0, 4.0]);
    assert_display(&mut calc, "STO g sqrt", "9.0000");
    assert_stack(&calc, [9.0, 4.0, 4.0, 4.0]);
    assert_eq!(calc.last_x_value(), last_x);
    assert_eq!(
        elements(&calc, MatrixName::A),
        [1.0, 9.0, 3.0, 4.0, 5.0, 6.0]
    );
    assert_eq!(indices(&calc), (1.0, 1.0));
    // The result lifts the next number here too.
    calc.press_keys("7").unwrap();
    assert_stack(&calc, [7.0, 9.0, 4.0, 4.0]);

    // The g forms never move R0 and R1, even in USER mode.
    calc.press_keys("f RCL 2 ENTER 2 RCL g sqrt f RCL").unwrap();
    assert_eq!(calc.x().to_f64(), 5.0);
    assert_eq!(indices(&calc), (1.0, 1.0));
}

/// Out-of-range elements are Error 3 for every instruction, and nothing changes.
#[test]
fn elements_out_of_range_are_error_3() {
    // Every instruction that takes a matrix letter, as keys.
    let plain = [
        "STO sqrt",
        "RCL sqrt",
        "STO + sqrt",
        "STO / sqrt",
        "RCL - sqrt",
        "RCL * sqrt",
        "f 4 sqrt",
        "f 5 sqrt",
        "f 6 sqrt",
    ];
    // (R0, R1) outside the 2×3 matrix A.
    for (row, column) in [
        ("3", "1"),
        ("1", "4"),
        ("0", "1"),
        ("1", "0"),
        ("2", "7"),
        ("1 CHS", "1"),
        ("1", "2 CHS"),
        ("1 0 0 0 0 0 0 0 0 0 0", "1"),
    ] {
        let mut calc = with_a_one_to_six();
        calc.press_keys(&format!("{row} STO 0 {column} STO 1 5"))
            .unwrap();
        for keys in plain {
            assert_fails(&mut calc, keys, 3);
        }
        // The same in USER mode, where the failing instruction must not move R0 and R1.
        calc.press_keys("f RCL").unwrap();
        for keys in ["STO sqrt", "RCL sqrt"] {
            assert_fails(&mut calc, keys, 3);
        }
        assert_eq!(
            elements(&calc, MatrixName::A),
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        );
    }
    // Matrix B is 0×0: it has no element at all.
    let mut calc = with_a_one_to_six();
    for keys in ["STO ex", "RCL ex", "STO + ex", "f 6 ex"] {
        assert_fails(&mut calc, keys, 3);
    }
    // The g forms: row in Y, column in X.
    for (row, column) in [(3, 1), (1, 4), (0, 1), (1, 0)] {
        let mut calc = with_a_one_to_six();
        calc.press_keys(&format!("7 ENTER 7 ENTER {row} ENTER {column}"))
            .unwrap();
        assert_fails(&mut calc, "STO g sqrt", 3);
        assert_fails(&mut calc, "RCL g sqrt", 3);
        assert_fails(&mut calc, "RCL g ex", 3);
    }
}

/// A descriptor where a number is needed is Error 1, and a matrix element holds a number.
#[test]
fn descriptors_with_elements_are_error_1() {
    // A descriptor in R0 or R1.
    for store in ["STO 0", "STO 1"] {
        let mut calc = with_a_one_to_six();
        calc.press_keys(&format!("RCL CHS ex {store} 5")).unwrap();
        for keys in ["STO sqrt", "RCL sqrt", "STO + sqrt", "f 6 sqrt", "f 4 sqrt"] {
            assert_fails(&mut calc, keys, 1);
        }
        calc.press_keys("f RCL").unwrap();
        assert_fails(&mut calc, "RCL sqrt", 1);
    }
    // A descriptor to store in an element: STO, STO arithmetic and x<>.
    let mut calc = with_a_one_to_six();
    calc.press_keys("RCL CHS ex").unwrap();
    for keys in ["STO sqrt", "STO + sqrt", "f 4 sqrt"] {
        assert_fails(&mut calc, keys, 1);
    }
    // A descriptor as the value in Z, or as the row or column in Y or X.
    let mut calc = with_a_one_to_six();
    calc.press_keys("RCL CHS ex 1 ENTER 1").unwrap();
    assert_fails(&mut calc, "STO g sqrt", 1);
    let mut calc = with_a_one_to_six();
    calc.press_keys("1 ENTER RCL CHS ex").unwrap();
    assert_fails(&mut calc, "RCL g sqrt", 1);
    let mut calc = with_a_one_to_six();
    calc.press_keys("RCL CHS ex 1 ENTER RCL CHS ex ").unwrap();
    assert_fails(&mut calc, "RCL g sqrt", 1);
    let mut calc = with_a_one_to_six();
    calc.press_keys("1 ENTER RCL CHS ex x<>y").unwrap();
    assert_fails(&mut calc, "RCL g sqrt", 1);
}

/// Register operations treat the element at R0 and R1 as a storage register, p. 173,
/// and do not move R0 and R1 even in USER mode.
#[test]
fn register_operations_on_an_element() {
    for user in [false, true] {
        let mut calc = with_a_one_to_six();
        calc.press_keys("2 STO 0 1 STO 1").unwrap();
        if user {
            calc.press_keys("f RCL").unwrap();
        }
        // a21 = 4.
        assert_display(&mut calc, "3 STO + sqrt", "3.0000");
        assert_eq!(elements(&calc, MatrixName::A)[3], 7.0);
        assert_display(&mut calc, "2 STO * sqrt", "2.0000");
        assert_eq!(elements(&calc, MatrixName::A)[3], 14.0);
        calc.press_keys("4 STO - sqrt").unwrap();
        assert_eq!(elements(&calc, MatrixName::A)[3], 10.0);
        calc.press_keys("5 STO / sqrt").unwrap();
        assert_eq!(elements(&calc, MatrixName::A)[3], 2.0);
        // RCL arithmetic: X = X op element.
        assert_display(&mut calc, "1 0 RCL + sqrt", "12.0000");
        assert_display(&mut calc, "RCL / sqrt", "6.0000");
        assert_display(&mut calc, "RCL - sqrt", "4.0000");
        assert_display(&mut calc, "RCL * sqrt", "8.0000");
        // x<> exchanges X with the element.
        assert_display(&mut calc, "f 4 sqrt", "2.0000");
        assert_eq!(elements(&calc, MatrixName::A)[3], 8.0);
        assert_eq!(indices(&calc), (2.0, 1.0));
        // Division by zero is Error 0 and leaves the element.
        calc.press_keys("0").unwrap();
        assert_fails(&mut calc, "STO / sqrt", 0);
        assert_eq!(elements(&calc, MatrixName::A)[3], 8.0);
    }
}

/// ISG and DSE on an element, including the skip in a program.
#[test]
fn isg_and_dse_on_an_element() {
    let mut calc = with_a(1, 2);
    calc.press_keys("f CHS 1 f RCL 1 . 0 0 3 0 1 STO sqrt")
        .unwrap();
    // The control number of the second element is 5.00501.
    calc.press_keys("5 . 0 0 5 0 1 STO sqrt f RCL").unwrap();
    // R0 and R1 are back at (1,1) after the last store; USER mode is off now.
    assert_eq!(indices(&calc), (1.0, 1.0));
    calc.press_keys("f 6 sqrt").unwrap();
    assert_eq!(elements(&calc, MatrixName::A), [2.00301, 5.00501]);
    calc.press_keys("f 5 sqrt f 5 sqrt").unwrap();
    assert_eq!(elements(&calc, MatrixName::A)[0], 0.00301);
    assert_eq!(indices(&calc), (1.0, 1.0));

    // The skip: ISG on 3.00301 gives 4 > 3 and skips the next line.
    let mut calc = with_a(1, 1);
    calc.press_keys("f CHS 1 3 . 0 0 3 0 1 STO sqrt").unwrap();
    key_in_program(
        &mut calc,
        &[
            ("f 6 sqrt", "42, 6,11"),
            ("8", "8"),
            ("STO 3", "44  3"),
            ("f 5 sqrt", "42, 5,11"),
            ("9", "9"),
            ("STO 4", "44  4"),
        ],
    );
    run_program(&mut calc);
    // ISG: 4.00301 > 3, so `8` is skipped and STO 3 stores X = 3.00301 (still in X).
    assert_eq!(reg(&calc, 3, false), 3.00301);
    // DSE: 3.00301 at or below the limit 3: the counter 4 - 1 = 3 <= 3, skip `9`.
    assert_eq!(reg(&calc, 4, false), 3.00301);
    assert_eq!(elements(&calc, MatrixName::A), [3.00301]);
}

/// A "User" line stores or recalls, moves R0 and R1 whether or not USER mode is on, and
/// skips the next line after the last element: the program of p. 176 squares matrix D.
#[test]
fn p176_program_squares_all_elements_of_d() {
    let mut calc = Calculator::new();
    calc.press_keys(&dim_keys(2, 3, "yx")).unwrap();
    calc.press_keys("f CHS 1 f RCL").unwrap();
    for n in 1..=6 {
        calc.press_keys(&format!("{n} STO yx")).unwrap();
    }
    calc.press_keys("f RCL").unwrap();
    assert!(!calc.display().annunciators.user);

    // f MATRIX 1, f LBL 4, RCL D, g x², "User" STO D, GTO 4.
    assert_display(&mut calc, "g R/S", "000-");
    assert_display(&mut calc, "f RDN", "000-");
    assert_display(&mut calc, "f CHS 1", "001-42,16, 1");
    assert_display(&mut calc, "f SST 4", "002-42,21, 4");
    assert_display(&mut calc, "RCL yx", "003-   45 14");
    assert_display(&mut calc, "g sqrt", "004-   43 11");
    // With USER mode on, STO D is the "User" instruction: `u` replaces the dash.
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "STO yx", "005u   44 14");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "GTO 4", "006-   22  4");
    // USER mode is off while the program runs: the annunciator has no effect.
    assert_display(&mut calc, "g R/S", "6.0000");
    assert!(!calc.display().annunciators.user);
    assert_eq!(calc.program_lines().len(), 6);
    assert!(calc.program_lines()[4].is_user_form());
    assert!(!calc.program_lines()[2].is_user_form());

    run_program(&mut calc);
    assert_eq!(calc.run_state(), RunState::Stopped);
    assert_eq!(
        elements(&calc, MatrixName::D),
        [1.0, 4.0, 9.0, 16.0, 25.0, 36.0]
    );
    // The last "User" STO wrapped R0 and R1 and skipped GTO 4, so the program ended.
    assert_eq!(indices(&calc), (1.0, 1.0));
    assert_eq!(calc.current_line(), 0);
    assert_eq!(calc.display().text, "36.0000");
    // The loop runs again on the squares.
    run_program(&mut calc);
    assert_eq!(
        elements(&calc, MatrixName::D),
        [1.0, 16.0, 81.0, 256.0, 625.0, 1296.0]
    );
}

/// A "User" RCL in a program, which skips its next line after the last element too.
#[test]
fn user_rcl_in_a_program_sums_the_elements() {
    let mut calc = with_a_one_to_six();
    assert_display(&mut calc, "g R/S", "000-");
    assert_display(&mut calc, "f RDN", "000-");
    assert_display(&mut calc, "f CHS 1", "001-42,16, 1");
    assert_display(&mut calc, "0", "002-       0");
    assert_display(&mut calc, "f SST 1", "003-42,21, 1");
    assert_display(&mut calc, "STO + 5", "004-44,40, 5");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "RCL sqrt", "005u   45 11");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "GTO 1", "006-   22  1");
    assert_display(&mut calc, "STO + 5", "007-44,40, 5");
    calc.press_keys("g R/S").unwrap();
    run_program(&mut calc);
    // R5 collects 0 + 1 + ... + 6 = 21: the last RCL skipped GTO 1 and fell to line 7.
    assert_eq!(reg(&calc, 5, false), 21.0);
    assert_eq!(calc.x().to_f64(), 6.0);
    assert_eq!(indices(&calc), (1.0, 1.0));
}

/// An error in a "User" line leaves R0 and R1 alone and stops the program there.
#[test]
fn user_line_error_leaves_r0_and_r1() {
    let mut calc = with_a_one_to_six();
    calc.press_keys("2 STO 0 9 STO 1").unwrap();
    calc.press_keys("g R/S f RDN f RCL").unwrap();
    assert_display(&mut calc, "RCL sqrt", "001u   45 11");
    calc.press_keys("f RCL g R/S").unwrap();
    let before = snapshot(&calc);
    run_program(&mut calc);
    assert_eq!(calc.display().text, "Error 3");
    assert_eq!(calc.current_line(), 1);
    calc.press_keys("ON").unwrap();
    assert_eq!(snapshot(&calc), before);
    assert_eq!(indices(&calc), (2.0, 9.0));
}

/// STO (i) and RCL (i) with a descriptor in I use the element of that matrix at R0 and
/// R1, p. 173; with a number in I they are unchanged, in USER mode too.
#[test]
fn descriptor_in_i_selects_the_matrix() {
    let mut calc = with_a_one_to_six();
    calc.press_keys(&dim_keys(2, 2, "ex")).unwrap();
    calc.press_keys("RCL CHS ex STO TAN").unwrap();
    assert_eq!(calc.index_value(), B);
    calc.press_keys("2 STO 0 1 STO 1").unwrap();
    assert_display(&mut calc, "7 STO COS", "7.0000");
    assert_eq!(elements(&calc, MatrixName::B), [0.0, 0.0, 7.0, 0.0]);
    assert_eq!(
        elements(&calc, MatrixName::A),
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
    assert_display(&mut calc, "RCL COS", "7.0000");
    assert_eq!(calc.y().to_f64(), 7.0);
    // Arithmetic, x<>, ISG and DSE.
    assert_display(&mut calc, "3 STO + COS", "3.0000");
    assert_eq!(elements(&calc, MatrixName::B)[2], 10.0);
    assert_display(&mut calc, "2 RCL * COS", "20.0000");
    assert_display(&mut calc, "f 4 COS", "10.0000");
    assert_eq!(elements(&calc, MatrixName::B)[2], 20.0);
    calc.press_keys("f 6 COS").unwrap();
    assert_eq!(elements(&calc, MatrixName::B)[2], 21.0);
    calc.press_keys("f 5 COS f 5 COS").unwrap();
    assert_eq!(elements(&calc, MatrixName::B)[2], 19.0);
    // Out of range for B: R1 = 3 and B is 2×2.
    calc.press_keys("3 STO 1").unwrap();
    for keys in ["STO COS", "RCL COS", "STO + COS", "f 4 COS", "f 6 COS"] {
        assert_fails(&mut calc, keys, 3);
    }
    // USER mode moves R0 and R1 by B's dimensions.
    calc.press_keys("1 STO 0 1 STO 1 f RCL").unwrap();
    for n in 1..=4 {
        calc.press_keys(&format!("{n} STO COS")).unwrap();
    }
    assert_eq!(elements(&calc, MatrixName::B), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(indices(&calc), (1.0, 1.0));
    calc.press_keys("RCL COS").unwrap();
    assert_eq!(indices(&calc), (1.0, 2.0));
    calc.press_keys("f RCL").unwrap();

    // With a number in I, (i) is the register, as before, and USER mode moves nothing.
    calc.press_keys("3 STO TAN 5 STO COS").unwrap();
    assert_eq!(reg(&calc, 3, false), 5.0);
    calc.press_keys("f RCL 6 STO COS RCL COS f RCL").unwrap();
    assert_eq!(reg(&calc, 3, false), 6.0);
    assert_eq!(calc.x().to_f64(), 6.0);
    assert_eq!(indices(&calc), (1.0, 2.0));
}

/// STO g (i) and RCL g (i) use Y and X and the matrix in I.
#[test]
fn g_forms_with_a_descriptor_in_i() {
    let mut calc = with_a_one_to_six();
    calc.press_keys("RCL CHS sqrt STO TAN").unwrap();
    calc.press_keys("2 ENTER 2").unwrap();
    assert_display(&mut calc, "RCL g COS", "5.0000");
    calc.press_keys("8 ENTER 1 ENTER 3").unwrap();
    assert_display(&mut calc, "STO g COS", "8.0000");
    assert_eq!(
        elements(&calc, MatrixName::A),
        [1.0, 2.0, 8.0, 4.0, 5.0, 6.0]
    );
    // A number in I is not a matrix: Error 11, and nothing changes.
    calc.press_keys("3 STO TAN 1 ENTER 1").unwrap();
    assert_fails(&mut calc, "STO g COS", 11);
    assert_fails(&mut calc, "RCL g COS", 11);
}

/// DIM I and RCL DIM I, p. 174: the matrix in I, Error 11 for a number.
#[test]
fn dim_i_and_rcl_dim_i() {
    let mut calc = Calculator::new();
    calc.press_keys("RCL CHS 10x STO TAN").unwrap();
    assert_eq!(calc.index_value(), C);
    // Y rows, X columns, as DIM C: 3 rows, 2 columns.
    assert_display(&mut calc, "3 ENTER 2 f SIN TAN", "2.0000");
    assert_eq!(dims(&calc, MatrixName::C), (3, 2));
    assert_stack(&calc, [2.0, 3.0, 0.0, 0.0]);
    // RCL DIM I recalls rows then columns, as RCL DIM C.
    assert_display(&mut calc, "RCL SIN TAN", "2.0000");
    assert_stack(&calc, [2.0, 3.0, 2.0, 3.0]);
    // The f in the abbreviated form is allowed before TAN.
    calc.press_keys("1 ENTER 4 f SIN f TAN").unwrap();
    assert_eq!(dims(&calc, MatrixName::C), (1, 4));
    // Error 10 when the pool has no room: the same as DIM C.
    calc.press_keys("9 ENTER 9").unwrap();
    assert_fails(&mut calc, "f SIN TAN", 10);
    // A descriptor in X or Y is Error 1.
    calc.press_keys("RCL CHS sqrt").unwrap();
    assert_fails(&mut calc, "f SIN TAN", 1);
    // A number in I is Error 11, for both.
    let mut calc = Calculator::new();
    calc.press_keys("3 STO TAN 2 ENTER 2").unwrap();
    assert_fails(&mut calc, "f SIN TAN", 11);
    assert_fails(&mut calc, "RCL SIN TAN", 11);
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
    // DIM (i) and RCL DIM (i) are unchanged: they use the number in X, not I.
    assert_display(&mut calc, "f SIN COS", "2.0000");
    assert_eq!(calc.highest_register(), 2);
    assert_display(&mut calc, "RCL SIN COS", "2.0000");
}

/// GTO I and GSB I use the letter of the descriptor in I as the label, p. 174.
#[test]
fn gto_i_and_gsb_i_with_a_descriptor() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("GTO TAN", "22 25"),
            ("1", "1"),
            ("R/S", "31"),
            ("f SST 10x", "42,21,13"),
            ("7", "7"),
            ("R/S", "31"),
        ],
    );
    // I = C: GTO I goes to LBL C.
    calc.press_keys("RCL CHS 10x STO TAN").unwrap();
    run_program(&mut calc);
    assert_eq!(calc.x().to_f64(), 7.0);
    assert_eq!(calc.current_line(), 0);
    // From the keyboard it only moves the line pointer.
    calc.press_keys("GTO CHS 0 0 0 GTO TAN").unwrap();
    assert_eq!(calc.current_line(), 4);
    // No LBL B: Error 4, as for a missing label.
    calc.press_keys("RCL CHS ex STO TAN").unwrap();
    assert_fails(&mut calc, "GTO TAN", 4);

    // GSB I runs the subroutine and returns.
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("GSB TAN", "32 25"),
            ("STO 5", "44  5"),
            ("R/S", "31"),
            ("f SST yx", "42,21,14"),
            ("9", "9"),
            ("g GSB", "43 32"),
        ],
    );
    calc.press_keys("RCL CHS yx STO TAN").unwrap();
    run_program(&mut calc);
    assert_eq!(reg(&calc, 5, false), 9.0);
    // GTO I and GSB I with a number in I keep their meaning: a label index 0 to 24.
    calc.press_keys("0 STO 5 2 3 STO TAN").unwrap();
    run_program(&mut calc);
    assert_eq!(reg(&calc, 5, false), 9.0);
    assert_eq!(calc.current_line(), 4);
    // Index 24 is label E, which the program does not have: Error 4 on line 1.
    calc.press_keys("2 4 STO TAN GTO CHS 0 0 0 R/S").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "Error 4");
    assert_eq!(calc.current_line(), 1);
}

/// Keycodes, listings, display and size of the new instructions. Sources: Owner's
/// Handbook pp. 144-146, 173-177 and 218, and the listings of the Advanced Functions
/// Handbook (`44 11`, `45 24`, `45,43,11`, `44,43,12`).
#[test]
fn listings_of_the_element_instructions() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("STO sqrt", "44 11"),
            ("STO f ex", "44 12"),
            ("RCL 1/x", "45 15"),
            ("RCL COS", "45 24"),
            ("STO g sqrt", "44,43,11"),
            ("RCL g yx", "45,43,14"),
            ("STO g COS", "44,43,24"),
            ("RCL g COS", "45,43,24"),
            ("STO + 10x", "44,40,13"),
            ("RCL * ex", "45,20,12"),
            ("RCL / COS", "45,10,24"),
            ("f 4 sqrt", "42, 4,11"),
            ("f 5 ex", "42, 5,12"),
            ("f 6 1/x", "42, 6,15"),
            ("f 4 COS", "42, 4,24"),
            ("f SIN TAN", "42,23,25"),
            ("RCL SIN TAN", "45,23,25"),
        ],
    );
    let bytes: Vec<u8> = calc.program_lines().iter().map(|op| op.bytes()).collect();
    // One byte each, except the arithmetic forms, STO g (i) and RCL g (i), which take two
    // (p. 218). `x<>`, DSE and ISG with a letter or (i) take one.
    assert_eq!(bytes, [1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1]);
    let a = ElementArg::Matrix(MatrixName::A);
    for (op, listing, size) in [
        (Op::StoUser(a), "44 11", 2),
        (Op::RclUser(a), "45 11", 2),
        (Op::StoUser(ElementArg::Indirect), "44 24", 2),
        (Op::RclUser(ElementArg::Indirect), "45 24", 2),
    ] {
        assert_eq!(op.listing().unwrap().to_string(), listing);
        assert_eq!(op.bytes(), size);
        assert!(op.is_user_form());
    }
}

/// The `u` line display, in P/R mode and with SST and BST, and the size it takes.
#[test]
fn user_lines_display_u_and_take_two_bytes() {
    let mut calc = Calculator::new();
    calc.press_keys("g R/S f RDN f RCL").unwrap();
    assert_display(&mut calc, "STO sqrt", "001u   44 11");
    assert_display(&mut calc, "RCL COS", "002u   45 24");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "STO sqrt", "003-   44 11");
    assert_display(&mut calc, "STO 1", "004-   44  1");
    assert_display(&mut calc, "GTO CHS 0 0 2", "002u   45 24");
    assert_display(&mut calc, "g SST", "001u   44 11");
    assert_display(&mut calc, "SST", "002u   45 24");
    assert_display(&mut calc, "SST", "003-   44 11");
    // 2 + 2 + 1 + 1 bytes is 6 of the 7 in one register.
    calc.press_keys("g R/S").unwrap();
    let status = calc.memory_status();
    assert_eq!((status.program_registers, status.spare_bytes), (1, 1));
    // I holding a number: a "User" (i) line is recorded all the same.
    assert_eq!(calc.program_lines()[1], Op::RclUser(ElementArg::Indirect));
}

/// `save_program` writes `u` for the "User" forms and `load_program` reads it back.
#[test]
fn program_text_round_trip_of_user_lines() {
    let mut calc = Calculator::new();
    calc.press_keys("g R/S f RDN f RCL STO sqrt RCL COS f RCL STO sqrt RCL g ex f 4 sqrt")
        .unwrap();
    calc.press_keys("STO g COS f SIN TAN g R/S").unwrap();
    let text = calc.save_program();
    assert_eq!(
        text,
        "# HP-15C program: 7 lines, 10 bytes\n\
         001u   44 11  # USER STO A\n\
         002u   45 24  # USER RCL (i)\n\
         003-   44 11  # STO A\n\
         004-45,43,12  # RCL g B\n\
         005-42, 4,11  # x⇄ A\n\
         006-44,43,24  # STO g (i)\n\
         007-42,23,25  # DIM I\n"
    );
    let mut other = Calculator::new();
    other.load_program(&text).unwrap();
    assert_eq!(other.program_lines(), calc.program_lines());
    assert_eq!(other.save_program(), text);

    // The line number is optional, and so is its dash; `u` may stand alone.
    for line in ["001u 44 11", "u 44 11", "u44,11", "001 u 44 11", "1u 44 11"] {
        let mut c = Calculator::new();
        c.load_program(line).unwrap();
        assert_eq!(
            c.program_lines(),
            [Op::StoUser(ElementArg::Matrix(MatrixName::A))],
            "{line}"
        );
    }
    // Without `u` the same keycodes are the plain forms.
    let mut c = Calculator::new();
    c.load_program("44 11\n45 24").unwrap();
    assert_eq!(
        c.program_lines(),
        [
            Op::Sto(hp15c_core::RegArg::Matrix(MatrixName::A)),
            Op::Rcl(hp15c_core::RegArg::Indirect)
        ]
    );
    // A dash and a `u` together is a malformed line number.
    assert!(Calculator::new().load_program("001-u 44 11").is_err());
    // `u` on anything but STO and RCL of A to E or (i) is rejected.
    for line in [
        "001u 44 1",
        "001u 43 32",
        "001u 45,43,11",
        "u 44 25",
        "u 44,40,11",
    ] {
        let err = Calculator::new().load_program(line).unwrap_err();
        assert_eq!(err.kind, ProgramTextErrorKind::NotUserForm, "{line}");
    }
    // A failed load keeps the old program.
    let before = calc.program_lines().to_vec();
    assert!(calc.load_program("001u 43 32").is_err());
    assert_eq!(calc.program_lines(), before);
}

/// With no matrix in use, STO and RCL of registers and their listings are as before.
#[test]
fn registers_and_their_listings_are_unchanged() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("STO 1", "44  1"),
            ("RCL . 5", "45 .5"),
            ("STO TAN", "44 25"),
            ("STO f TAN", "44 25"),
            ("STO COS", "44 24"),
            ("RCL f COS", "45 24"),
            ("STO + . 3", "44,40,.3"),
        ],
    );
    // Nothing of this is a "User" form while USER mode is off.
    assert!(calc.program_lines().iter().all(|op| !op.is_user_form()));
    // With USER mode on, STO 1, RCL .5 and STO I are plain still.
    let mut keys = Calculator::new();
    keys.press_keys("g R/S f RDN f RCL STO 1 STO TAN RCL . 5 STO + sqrt")
        .unwrap();
    keys.press_keys("g R/S").unwrap();
    assert!(keys.program_lines().iter().all(|op| !op.is_user_form()));
    // STO f sqrt is STO A now.
    let mut calc = with_a(1, 1);
    calc.press_keys("f CHS 1 7 STO f sqrt").unwrap();
    assert_eq!(elements(&calc, MatrixName::A), [7.0]);
    calc.press_keys("0 RCL f sqrt").unwrap();
    assert_eq!(calc.x().to_f64(), 7.0);
}

/// A program with a "User" line survives a serde round trip.
#[test]
fn elements_survive_serialization_in_programs() {
    let mut calc = with_a_one_to_six();
    calc.press_keys("g R/S f RDN f RCL STO sqrt f RCL g R/S")
        .unwrap();
    assert_eq!(
        calc.program_lines(),
        [Op::StoUser(ElementArg::Matrix(MatrixName::A))]
    );
    #[cfg(feature = "serde")]
    {
        let json = serde_json::to_value(&calc).unwrap();
        let back: Calculator = serde_json::from_value(json).unwrap();
        assert_eq!(back.program_lines(), calc.program_lines());
        assert_eq!(back.matrix(MatrixName::A), calc.matrix(MatrixName::A));
    }
}
