//! Matrix descriptors and matrix memory checked against Section 12 of the HP-15C Owner's
//! Handbook ("Calculating With Matrices") and Appendices A, B and C. Page numbers are the
//! printed ones.
//!
//! This file covers dimensioning, descriptors, the result matrix and the memory pool, then
//! single matrix elements: STO and RCL through R0 and R1 or through the stack, USER mode
//! and the `u` program lines, register operations on elements, and descriptors in I.
//! The matrix operations (+ − × ÷, CHS, 1/x and MATRIX 4 to 9) and the complex-matrix
//! transforms (Py,x, Cy,x and MATRIX 2 and 3) are at the end.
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
        s += &format!(
            " {name}{:?}",
            (m.rows(), m.cols(), m.is_lu(), m.pivots(), m.elements())
        );
    }
    s
}

/// Presses `keys`, which must end in `Error n`, and checks that nothing in the snapshot
/// changed. The next key (ON) only clears the error.
#[track_caller]
fn assert_fails(calc: &mut Calculator, keys: &str, n: u8) {
    let before = snapshot(calc);
    assert_display(calc, keys, &format!(" Error {n:>2}"));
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
    assert_display(&mut calc, "3", "3");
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
    assert_display(&mut calc, "RCL f CHS ex", "b     0  0");
    assert_eq!(calc.x_value(), B);
    // RCL DIM A: columns in X, rows in Y.
    assert_display(&mut calc, "RCL f SIN sqrt", "3.0000");
    assert_display(&mut calc, "x<>y", "2.0000");
    // The keystrokes in the Handbook leave out the f.
    assert_display(&mut calc, "RCL CHS sqrt", "A     2  3");
    assert_display(&mut calc, "RCL SIN sqrt", "3.0000");
    assert_display(&mut calc, "x<>y", "2.0000");
    // The five names and the 11-character layout of the display.
    for (letter, text) in [
        ("sqrt", "A     0  0"),
        ("ex", "b     0  0"),
        ("10x", "C     0  0"),
        ("yx", "d     0  0"),
        ("1/x", "E     0  0"),
    ] {
        let mut calc = Calculator::new();
        assert_display(&mut calc, &format!("RCL CHS {letter}"), text);
    }
    assert_display(&mut with_a(4, 4), "RCL CHS sqrt", "A     4  4");
    assert_display(&mut with_a(46, 1), "RCL CHS sqrt", "A    46  1");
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
    assert_display(&mut calc, "g RCL", "19 46  0-0");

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

/// Copying A into B, p. 150, and storing a number in every element, p. 147.
#[test]
fn copy_and_fill() {
    let mut calc = with_a(2, 3);
    assert_display(&mut calc, "RCL CHS sqrt", "A     2  3");
    // STO MATRIX B redimensions B and copies A; the descriptor stays in X.
    assert_display(&mut calc, "STO CHS ex", "A     2  3");
    assert_eq!(dims(&calc, MatrixName::B), (2, 3));
    assert_display(&mut calc, "RCL CHS ex", "b     2  3");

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
    assert_display(&mut calc, "RCL f EEX", "A     0  0");

    // f RESULT C designates C and leaves the stack alone.
    let mut calc = Calculator::new();
    calc.press_keys(&dim_keys(2, 3, "10x")).unwrap();
    assert_display(&mut calc, "f EEX 10x", "3.0000");
    assert_eq!(calc.result_matrix(), MatrixName::C);
    assert_stack(&calc, [3.0, 2.0, 0.0, 0.0]);
    // RCL RESULT puts the descriptor of the result matrix in X and lifts the stack.
    assert_display(&mut calc, "RCL f EEX", "C     2  3");
    assert_eq!(stack(&calc), [C, num(3.0), num(2.0), num(0.0)]);
    // The abbreviated form without the f, as in the Handbook.
    assert_display(&mut calc, "RCL EEX", "C     2  3");
    // STO RESULT designates the matrix whose descriptor is in X.
    calc.press_keys("RCL CHS ex").unwrap();
    assert_display(&mut calc, "STO f EEX", "b     0  0");
    assert_eq!(calc.result_matrix(), MatrixName::B);
    calc.press_keys("RCL CHS yx").unwrap();
    assert_display(&mut calc, "STO EEX", "d     0  0");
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
    assert_display(&mut calc, "g ENTER", "A     2  2");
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
        assert_eq!(calc.display().text, " Error  1", "{name}, descriptor in X");
        assert_eq!(snapshot(&calc), before, "{name}");
        // The descriptor in Y and 5 in X: only the tests that compare with Y fail. The
        // others see X = 5 alone and, when they hold, run the line that follows (9).
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt 5").unwrap();
        key_in_program(&mut calc, &[(keys, listing), ("9", "9")]);
        run_program(&mut calc);
        let holds = matches!(name, "x>0" | "x≥0");
        let want = match (compares_y, holds) {
            (true, _) => " Error  1",
            (false, true) => "9.0000",
            (false, false) => "5.0000",
        };
        assert_eq!(calc.display().text, want, "{name}, descriptor in Y");
    }
}

/// Operations that are not matrix operations meet a descriptor: Error 1 and nothing
/// changes (Appendix A, p. 206). Py,x, Cy,x and MATRIX 2 give Error 1 for now; the
/// arithmetic, CHS and 1/x are matrix operations (see `matrix_operations` below).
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
    let of_y_and_x = ["yx", "g yx", "g 1/x", "f 1", "g 1", "S+", "g S+"];
    for keys in of_y_and_x {
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt 5").unwrap();
        assert_fails(&mut calc, keys, 1);
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt RCL CHS ex").unwrap();
        assert_fails(&mut calc, keys, 1);
    }
    // Py,x and Cy,x with a number in X keep their numeric meaning, so a descriptor in Y
    // is Error 1 (a descriptor in X is a matrix transform, tested below).
    for keys in ["f +", "g +"] {
        let mut calc = with_a(2, 2);
        calc.press_keys("RCL CHS sqrt 5").unwrap();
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
    assert_eq!(calc.display().text, " Error  1");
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
    assert_eq!(calc.display().text, " Error 10");
    assert_eq!(calc.current_line(), 6);
    assert_eq!(dims(&calc, MatrixName::A), (0, 0));
}

/// MEM counts matrix elements (pp. 140, 215 and 218): one register each.
#[test]
fn mem_counts_matrix_elements() {
    let mut calc = Calculator::new();
    assert_display(&mut calc, "g RCL", "19 46  0-0");
    calc.press_keys("2 ENTER 3 f SIN sqrt").unwrap();
    assert_display(&mut calc, "g RCL", "19 40  0-0");
    let status = calc.memory_status();
    assert_eq!(
        (status.highest_data_register, status.uncommitted_registers),
        (19, 40)
    );
    // Another matrix, and a program line next to them.
    calc.press_keys("4 ENTER 4 f SIN ex").unwrap();
    assert_display(&mut calc, "g RCL", "19 24  0-0");
    calc.press_keys("g R/S 1").unwrap();
    assert_display(&mut calc, "g RCL", "19 23  1-6");
    calc.press_keys("g R/S").unwrap();
    // MATRIX 0 gives the registers back.
    calc.press_keys("f CHS 0").unwrap();
    assert_display(&mut calc, "g RCL", "19 45  1-6");
    // 64 elements need dd = 1.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    assert_display(&mut calc, "g RCL", " 1 64  0-0");
    calc.press_keys("8 ENTER 8 f SIN sqrt").unwrap();
    assert_display(&mut calc, "g RCL", " 1  0  0-0");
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
    assert_display(&mut calc, "g RCL", " 1 63  1-6");
    assert_dim_fails(&mut calc, 8, 8, "sqrt");
    calc.press_keys(&dim_keys(63, 1, "sqrt")).unwrap();
    assert_display(&mut calc, "g RCL", " 1  0  1-6");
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
    assert_eq!(calc.display().text, " Error  4");
    calc.press_keys("ON g R/S").unwrap();
    assert_eq!(calc.program_lines().len(), 7);

    // The complex stack takes 5 registers: 59 are left with dd = 1.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS g 4 8").unwrap();
    assert!(calc.is_complex_mode());
    assert_dim_fails(&mut calc, 60, 1, "sqrt");
    calc.press_keys(&dim_keys(59, 1, "sqrt")).unwrap();
    assert_display(&mut calc, "g RCL", " 1  0  0-0");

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
    assert_display(&mut calc, "g RCL", "29  0  0-0");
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
    assert_display(&mut calc, "g RCL", "19 44  2-0");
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
    assert_eq!(calc.display().text, "b     2  3");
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
    assert_display(&mut calc, "RCL CHS ex", "b     2  1");
    assert_display(&mut calc, "RCL CHS sqrt", "A     2  2");
    assert_eq!(calc.y_value(), B);
    // f MATRIX 0 clears all matrices.
    calc.press_keys("f CHS 0").unwrap();
    assert_display(&mut calc, "RCL CHS sqrt", "A     0  0");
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
    assert_eq!(calc.display().text, "C     0  0");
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
    assert_eq!(calc.display().text, " Error 11");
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
    assert_eq!(back.display().text, "A     2  3");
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
    assert_display(&mut calc, "9", "9");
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
    assert_display(&mut calc, "2 ENTER 1", "1");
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

/// A negative row or column counts as its absolute value, in every instruction, and in USER
/// mode R0 and R1 move away from zero. Measured on the HP-15C ROM in a simulator
/// (2026-12-14). Check r3-52 item 3 in `docs/checks-round3.md` recorded Error 3 for a
/// negative row on the real calculator, which the ROM does not reproduce.
#[test]
fn a_negative_row_or_column_is_its_absolute_value() {
    // A is 2×3 with 1 to 6 in row order. R0 = -1 and R1 = -2 name A(1, 2).
    let mut calc = with_a_one_to_six();
    calc.press_keys("1 CHS STO 0 2 CHS STO 1").unwrap();
    assert_display(&mut calc, "RCL sqrt", "2.0000");
    assert_display(&mut calc, "9 STO sqrt", "9.0000");
    assert_eq!(elements(&calc, MatrixName::A)[1], 9.0);
    assert_display(&mut calc, "STO + sqrt", "9.0000");
    assert_eq!(elements(&calc, MatrixName::A)[1], 18.0);
    assert_display(&mut calc, "f 4 sqrt", "18.0000");
    assert_eq!(elements(&calc, MatrixName::A)[1], 9.0);
    // The g forms: row 2 and column 3 from Y and X.
    assert_display(&mut calc, "2 CHS ENTER 3 CHS RCL g sqrt", "6.0000");
    // A row of 29 is still outside the matrix, as is -29.
    calc.press_keys("2 9 CHS STO 0").unwrap();
    assert_fails(&mut calc, "RCL sqrt", 3);

    // USER mode: the register that moves grows in magnitude and keeps its sign and
    // fraction, so -1 and -2 go to -1 and -3, then (column 3 being the last) to -2 and 1.
    let mut calc = with_a_one_to_six();
    calc.press_keys("1 CHS STO 0 2 CHS STO 1 f RCL RCL sqrt")
        .unwrap();
    assert_eq!(indices(&calc), (-1.0, -3.0));
    calc.press_keys("RCL sqrt").unwrap();
    assert_eq!(indices(&calc), (-2.0, 1.0));
    // A fraction stays, also where a column starts over: -1.5 and 3.5 give -2.5 and 1.5.
    let mut calc = with_a_one_to_six();
    calc.press_keys("1 . 5 CHS STO 0 3 . 5 STO 1 f RCL RCL sqrt")
        .unwrap();
    assert_eq!(indices(&calc), (-2.5, 1.5));
    // After the last element both registers start over, keeping their fractions.
    let mut calc = with_a_one_to_six();
    calc.press_keys("2 . 5 CHS STO 0 3 CHS STO 1 f RCL RCL sqrt")
        .unwrap();
    assert_eq!(indices(&calc), (-1.5, 1.0));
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
    assert_display(&mut calc, "RCL yx", "003- 45 14");
    assert_display(&mut calc, "g sqrt", "004- 43 11");
    // With USER mode on, STO D is the "User" instruction: `u` replaces the dash.
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "STO yx", "005u 44 14");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "GTO 4", "006-  22 4");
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
    assert_display(&mut calc, "0", "002-     0");
    assert_display(&mut calc, "f SST 1", "003-42,21, 1");
    assert_display(&mut calc, "STO + 5", "004-44,40, 5");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "RCL sqrt", "005u 45 11");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "GTO 1", "006-  22 1");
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
    assert_display(&mut calc, "RCL sqrt", "001u 45 11");
    calc.press_keys("f RCL g R/S").unwrap();
    let before = snapshot(&calc);
    run_program(&mut calc);
    assert_eq!(calc.display().text, " Error  3");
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
}

/// Measured on an original HP-15C (2026-12-09), checks 25, 25b and 25c: with a number in
/// I, STO g (i) and RCL g (i) use register (i), ignoring the row in Y and the column in
/// X but consuming them.
#[test]
fn g_forms_with_a_number_in_i() {
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 2 f SIN sqrt 5 STO TAN").unwrap();
    assert_display(&mut calc, "7 ENTER 1 ENTER 1 STO g COS", "7.0000");
    assert_eq!(elements(&calc, MatrixName::A), [0.0; 4]);
    assert_eq!(calc.register_by_number(5).map(|r| r.to_f64()), Ok(7.0));
    // The stack dropped twice and LASTx is untouched.
    assert_stack(&calc, [7.0, 5.0, 5.0, 5.0]);
    assert_eq!(calc.last_x().to_f64(), 0.0);

    // From a reset, with no matrix: the row and column are not looked at.
    let mut calc = Calculator::new();
    calc.press_keys("5 STO TAN").unwrap();
    assert_display(&mut calc, "8 ENTER 2 ENTER 2 STO g COS", "8.0000");
    assert_display(&mut calc, "RCL 5", "8.0000");
    assert_display(&mut calc, "2 ENTER 2 RCL g COS", "8.0000");
    // RCL g (i) replaced Y and X by the register.
    assert_stack(&calc, [8.0, 8.0, 8.0, 8.0]);
    assert_eq!(calc.last_x().to_f64(), 0.0);

    // The same Error 3 rules as STO (i): above 65, or above dd.
    calc.press_keys("6 6 STO TAN 1 ENTER 1").unwrap();
    assert_fails(&mut calc, "STO g COS", 3);
    assert_fails(&mut calc, "RCL g COS", 3);
    calc.press_keys("1 0 f SIN COS 2 0 STO TAN 1 ENTER 1")
        .unwrap();
    assert_fails(&mut calc, "STO g COS", 3);
}

/// Check 54 in docs/checks-round3.md, measured on an original HP-15C (2026-12-12): with a
/// number in I, STO g (i) and RCL g (i) accept descriptors as the value stored, as the
/// row and as the column. From `2 ENTER 2 f DIM A` and `5 STO I`, with ← between the
/// parts and no reset.
#[test]
fn g_forms_with_a_number_in_i_accept_descriptors() {
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 2 f SIN sqrt 5 STO TAN").unwrap();
    // The descriptor is stored in R5, and X shows the stored value.
    assert_display(
        &mut calc,
        "RCL CHS sqrt ENTER 1 ENTER 1 STO g COS",
        "A     2  2",
    );
    // As the row in Y.
    calc.press_keys("BSP").unwrap();
    assert_display(&mut calc, "7 ENTER RCL CHS sqrt 1 STO g COS", "7.0000");
    // As the column in X; R5 holds 7 from the step before.
    calc.press_keys("BSP").unwrap();
    assert_display(&mut calc, "1 ENTER RCL CHS sqrt RCL g COS", "7.0000");
    // With a descriptor in I nothing changes: Error 1 for a descriptor as row or column
    // or as the value stored.
    let mut calc = with_a_one_to_six();
    calc.press_keys("RCL CHS sqrt STO TAN").unwrap();
    calc.press_keys("RCL CHS sqrt 1").unwrap();
    assert_fails(&mut calc, "RCL g COS", 1);
    calc.press_keys("1 RCL CHS sqrt").unwrap();
    assert_fails(&mut calc, "STO g COS", 1);
    calc.press_keys("RCL CHS sqrt 1 ENTER 1").unwrap();
    assert_fails(&mut calc, "STO g COS", 1);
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
    assert_eq!(calc.display().text, " Error  4");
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
    assert_display(&mut calc, "STO sqrt", "001u 44 11");
    assert_display(&mut calc, "RCL COS", "002u 45 24");
    calc.press_keys("f RCL").unwrap();
    assert_display(&mut calc, "STO sqrt", "003- 44 11");
    assert_display(&mut calc, "STO 1", "004-  44 1");
    assert_display(&mut calc, "GTO CHS 0 0 2", "002u 45 24");
    assert_display(&mut calc, "g SST", "001u 44 11");
    assert_display(&mut calc, "SST", "002u 45 24");
    assert_display(&mut calc, "SST", "003- 44 11");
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

// ---------------------------------------------------------------------------------------
// Matrix operations (Owner's Handbook pp. 147-160, 174-179 and Appendix A; Advanced
// Functions Handbook pp. 82-84 and 98-100)
// ---------------------------------------------------------------------------------------

/// Keys that key in `text`: digits, a decimal point, a leading `-` and an exponent such as
/// `1E-10`.
fn number_keys(text: &str) -> String {
    let (mantissa, exponent) = match text.split_once('E') {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let negative = mantissa.starts_with('-');
    let spell = |t: &str| {
        t.chars()
            .filter(|c| *c != '-')
            .map(String::from)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut keys = spell(mantissa);
    if negative {
        keys += " CHS";
    }
    if let Some(e) = exponent {
        keys += " EEX";
        if e.starts_with('-') {
            keys += " CHS";
        }
        keys += &format!(" {}", spell(e));
    }
    keys
}

/// Dimensions matrix `letter` (a key: `sqrt` for A) to `rows` × `cols` and fills it row by
/// row with `values`, through USER-mode STO.
fn fill(calc: &mut Calculator, letter: &str, rows: u32, cols: u32, values: &[&str]) {
    assert_eq!(values.len(), (rows * cols) as usize);
    calc.press_keys(&dim_keys(rows, cols, letter)).unwrap();
    calc.press_keys("f CHS 1 f RCL").unwrap();
    for v in values {
        calc.press_keys(&format!("{} STO {letter}", number_keys(v)))
            .unwrap();
    }
    calc.press_keys("f RCL").unwrap();
}

/// The key of matrix `name` on the letter keys.
fn letter(name: MatrixName) -> &'static str {
    ["sqrt", "ex", "10x", "yx", "1/x"][name.index()]
}

/// Keys for `RCL MATRIX name`.
fn rcl(name: MatrixName) -> String {
    format!("RCL f CHS {}", letter(name))
}

/// Keys for `RESULT name`.
fn result_keys(name: MatrixName) -> String {
    format!("f EEX {}", letter(name))
}

const MA: MatrixName = MatrixName::A;
const MB: MatrixName = MatrixName::B;
const MC: MatrixName = MatrixName::C;
const MD: MatrixName = MatrixName::D;

/// A calculator with the matrices of `spec` filled: `(name, rows, cols, values)`.
fn with(spec: &[(MatrixName, u32, u32, &[&str])]) -> Calculator {
    let mut calc = Calculator::new();
    for &(name, rows, cols, values) in spec {
        fill(&mut calc, letter(name), rows, cols, values);
    }
    calc
}

/// Asserts that the matrix has the given elements to within 5 in the 9th significant digit
/// (the Handbook shows 4 or fewer decimals).
#[track_caller]
fn assert_elements(calc: &Calculator, name: MatrixName, expected: &[f64]) {
    let actual = elements(calc, name);
    assert_eq!(actual.len(), expected.len(), "{name}: {actual:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= e.abs() * 1e-9 + 1e-300,
            "{name}: {actual:?} against {expected:?}"
        );
    }
}

/// Solving A·C = B, pp. 139-140: A = [[3.8, 7.2], [1.3, −.9]], B = [16.5, −22.1]ᵀ.
#[test]
fn solve_linear_system_p139() {
    let mut calc = with(&[
        (MA, 2, 2, &["3.8", "7.2", "1.3", "-.9"]),
        (MB, 2, 1, &["16.5", "-22.1"]),
    ]);
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, "/", "C     2  1");
    assert_eq!(dims(&calc, MC), (2, 1));
    assert_elements(&calc, MC, &[-11.28873239, 8.249608762]);
    // The display of the elements in FIX 4: -11.2887 and 8.2496.
    calc.press_keys("f 7 4 f CHS 1 f RCL").unwrap();
    assert_display(&mut calc, "RCL 10x", "-11.2887");
    assert_display(&mut calc, "RCL 10x", "8.2496");
    calc.press_keys("f RCL").unwrap();
    // A has been replaced by its LU decomposition (p. 148); B is unchanged.
    assert!(calc.matrix(MA).is_lu());
    assert!(!calc.matrix(MB).is_lu());
    assert_elements(&calc, MB, &[16.5, -22.1]);
}

/// Transposing B in place, p. 151.
#[test]
fn transpose_p151() {
    let mut calc = with(&[(MB, 2, 3, &["1", "2", "3", "4", "5", "9"])]);
    // A descriptor in X, a number in Y and something in LASTx stay as they are.
    calc.press_keys("5 ENTER RCL f CHS ex").unwrap();
    let before = (stack(&calc), calc.last_x_value());
    assert_display(&mut calc, "f CHS 4", "b     3  2");
    assert_eq!(dims(&calc, MB), (3, 2));
    assert_elements(&calc, MB, &[1.0, 4.0, 2.0, 5.0, 3.0, 9.0]);
    assert_eq!((stack(&calc), calc.last_x_value()), before);
    // Transposing again restores B.
    assert_display(&mut calc, "f CHS 4", "b     2  3");
    assert_elements(&calc, MB, &[1.0, 2.0, 3.0, 4.0, 5.0, 9.0]);
}

/// Matrix and scalar, pp. 152-153: 2·A into B, then B − 1.
#[test]
fn scalar_with_a_matrix_pp152_153() {
    let mut calc = with(&[(MA, 2, 3, &["1", "2", "3", "4", "5", "9"])]);
    calc.press_keys(&result_keys(MB)).unwrap();
    assert_display(&mut calc, &format!("{} 2", rcl(MA)), "2");
    assert_display(&mut calc, "*", "b     2  3");
    assert_elements(&calc, MB, &[2.0, 4.0, 6.0, 8.0, 10.0, 18.0]);
    // B is the result matrix and the matrix in Y: 1 − gives B − 1 in B.
    assert_display(&mut calc, "1", "1");
    assert_display(&mut calc, "-", "b     2  3");
    assert_elements(&calc, MB, &[1.0, 3.0, 5.0, 7.0, 9.0, 17.0]);
    assert_eq!(calc.x_value(), B);
}

/// B − A into C, pp. 153-154.
#[test]
fn subtract_matrices_pp153_154() {
    let mut calc = with(&[
        (MA, 2, 3, &["1", "2", "3", "4", "5", "9"]),
        (MB, 2, 3, &["1", "3", "5", "7", "9", "17"]),
    ]);
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, "-", "C     2  3");
    assert_elements(&calc, MC, &[0.0, 1.0, 2.0, 3.0, 4.0, 8.0]);
    // A and B are unchanged.
    assert_elements(&calc, MA, &[1.0, 2.0, 3.0, 4.0, 5.0, 9.0]);
    assert_elements(&calc, MB, &[1.0, 3.0, 5.0, 7.0, 9.0, 17.0]);
}

/// MATRIX 5 with Y = A and X = B into C, p. 155.
#[test]
fn transpose_multiply_p155() {
    let mut calc = with(&[
        (MA, 2, 3, &["1", "2", "3", "4", "5", "9"]),
        (MB, 2, 3, &["1", "3", "5", "7", "9", "17"]),
    ]);
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MA), rcl(MB)))
        .unwrap();
    assert_display(&mut calc, "f CHS 5", "C     3  3");
    assert_elements(
        &calc,
        MC,
        &[29.0, 39.0, 73.0, 37.0, 51.0, 95.0, 66.0, 90.0, 168.0],
    );
}

/// Solving A·D = B with a 2×3 B, pp. 157-158. A is replaced by its LU form.
#[test]
fn divide_matrices_pp157_158() {
    let mut calc = with(&[
        (MA, 2, 2, &["1", "1", ".24", ".86"]),
        (
            MB,
            2,
            3,
            &["274", "233", "331", "120.32", "112.96", "151.36"],
        ),
    ]);
    calc.press_keys(&result_keys(MD)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, "/", "d     2  3");
    assert_eq!(
        elements(&calc, MD),
        [186.0, 141.0, 215.0, 88.0, 92.0, 116.0]
    );
    assert_display(&mut calc, &rcl(MA), "A--   2  2");
    assert_elements(&calc, MB, &[274.0, 233.0, 331.0, 120.32, 112.96, 151.36]);
}

/// Measured on an original HP-15C (2026-12-09), checks 26 and 26b: a zero pivot becomes
/// 10^-10 times the power of ten of the largest element of its column.
#[test]
fn zero_pivot_follows_the_power_of_ten_of_the_column() {
    for (value, det) in [("2", 2e-10), ("5 0", 5e-8)] {
        let values = [value; 4];
        let mut calc = with(&[(MA, 2, 2, &values)]);
        calc.press_keys(&result_keys(MC)).unwrap();
        calc.press_keys(&rcl(MA)).unwrap();
        calc.press_keys("f CHS 9").unwrap();
        assert_eq!(
            calc.x().to_f64(),
            det,
            "determinant of the matrix of {value}s"
        );
    }
}

/// The LU decompositions of the Advanced Functions Handbook, through MATRIX 9 into C.
#[test]
fn lu_decomposition_and_determinant_afh() {
    // (values, expected U/L elements, determinant, pivot record)
    type Case = ([&'static str; 4], [f64; 4], f64, [usize; 2]);
    let cases: [Case; 4] = [
        // p. 82.
        (["2", "3", "1", "1"], [2.0, 3.0, 0.5, -0.5], -1.0, [0, 1]),
        // pp. 98-99: one interchange.
        (["0", "1", "1", "2"], [1.0, 2.0, 0.0, 1.0], -1.0, [1, 1]),
        // Singular: the rounded multiplier leaves U22 = 1 − .3333333333 × 3 = 1E-10.
        (
            ["3", "3", "1", "1"],
            [3.0, 3.0, 0.3333333333, 1e-10],
            3e-10,
            [0, 1],
        ),
        // pp. 99-100: U22 would be 0 and becomes 10^-10 times the power of ten of the
        // largest element of its column (3).
        (
            ["3", "3", "1", "9.999999999E-1"],
            [3.0, 3.0, 0.3333333333, 1e-10],
            3e-10,
            [0, 1],
        ),
    ];
    for (values, lu, det, pivots) in cases {
        let mut calc = with(&[(MA, 2, 2, &values)]);
        calc.press_keys(&result_keys(MC)).unwrap();
        calc.press_keys(&rcl(MA)).unwrap();
        // The determinant replaces X, the descriptor of A moves to LASTx.
        calc.press_keys("f CHS 9").unwrap();
        assert_eq!(calc.x().to_f64(), det, "determinant of {values:?}");
        assert_eq!(calc.last_x_value(), A);
        assert_elements(&calc, MC, &lu);
        assert!(calc.matrix(MC).is_lu());
        assert_eq!(calc.matrix(MC).pivots(), pivots);
        // A is unchanged.
        assert!(!calc.matrix(MA).is_lu());
        assert_eq!(calc.matrix(MA).len(), 4);
        assert_display(&mut calc, &rcl(MC), "C--   2  2");
    }
}

/// A determinant is 0 only by underflow (pp. 99-100), and a singular matrix still
/// inverts to something large.
#[test]
fn singular_matrices_get_a_tiny_pivot() {
    let mut calc = with(&[(MA, 2, 2, &["0", "0", "0", "0"])]);
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    // 1E-99 × 1E-99 underflows.
    assert_eq!(calc.x().to_f64(), 0.0);
    // The result matrix is A here, so A now holds the decomposition 1E-99, 0, 0, 1E-99.
    assert!(calc.matrix(MA).is_lu());
    assert_elements(&calc, MA, &[1e-99, 0.0, 0.0, 1e-99]);
}

/// MATRIX 9 with R = X decomposes X in place; an X already in LU form is used as it is
/// and copied, pivots included.
#[test]
fn determinant_of_an_lu_form() {
    let mut calc = with(&[(MA, 2, 2, &["0", "1", "1", "2"])]);
    // RESULT is A: X is overwritten with its decomposition.
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert_eq!(calc.x().to_f64(), -1.0);
    assert!(calc.matrix(MA).is_lu());
    assert_eq!(calc.matrix(MA).pivots(), [1, 1]);
    assert_elements(&calc, MA, &[1.0, 2.0, 0.0, 1.0]);
    // Again with A in LU form: the determinant is the same, and nothing is decomposed
    // again (that would give another matrix).
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert_eq!(calc.x().to_f64(), -1.0);
    assert_elements(&calc, MA, &[1.0, 2.0, 0.0, 1.0]);
    // Into C: a copy with the pivot record.
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert_eq!(calc.x().to_f64(), -1.0);
    assert_eq!(calc.matrix(MC), calc.matrix(MA));
    assert_eq!(calc.matrix(MC).pivots(), [1, 1]);
}

/// 1/x: the inverse goes to R, X is left alone unless it is R, and an LU form is used as
/// it is (Advanced Functions Handbook p. 83).
#[test]
fn reciprocal_of_a_matrix() {
    let mut calc = with(&[(MA, 2, 2, &["2", "3", "1", "1"])]);
    calc.press_keys("7 ENTER 8 ENTER").unwrap();
    calc.press_keys(&format!("{} {}", result_keys(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, "1/x", "b     2  2");
    assert_elements(&calc, MB, &[-1.0, 3.0, 1.0, -2.0]);
    // LASTx has the descriptor of A, X that of B, Y Z T are as they were.
    assert_eq!(calc.last_x_value(), A);
    assert_eq!(stack(&calc), [B, num(8.0), num(8.0), num(7.0)]);
    assert!(!calc.matrix(MA).is_lu());
    // The inverse of an LU form equals the inverse of the original.
    calc.press_keys(&format!("{} {} f CHS 9", result_keys(MC), rcl(MA)))
        .unwrap();
    assert!(calc.matrix(MC).is_lu());
    calc.press_keys(&format!("{} {}", result_keys(MD), rcl(MC)))
        .unwrap();
    assert_display(&mut calc, "1/x", "d     2  2");
    assert_eq!(calc.matrix(MD).elements(), calc.matrix(MB).elements());
    // The result is a plain matrix, and R may be X: C is overwritten by its inverse.
    assert!(!calc.matrix(MD).is_lu());
    calc.press_keys(&format!("{} {}", result_keys(MC), rcl(MC)))
        .unwrap();
    assert_display(&mut calc, "1/x", "C     2  2");
    assert!(!calc.matrix(MC).is_lu());
    assert_elements(&calc, MC, &[-1.0, 3.0, 1.0, -2.0]);
    // A pivoted matrix.
    let mut calc = with(&[(MA, 2, 2, &["0", "1", "1", "2"])]);
    calc.press_keys(&format!("{} {}", result_keys(MB), rcl(MA)))
        .unwrap();
    calc.press_keys("1/x").unwrap();
    assert_elements(&calc, MB, &[-2.0, 1.0, 1.0, 0.0]);
}

/// ÷ replaces X by its decomposition once and reuses it afterwards.
#[test]
fn division_reuses_the_lu_form() {
    let mut calc = with(&[
        (MA, 2, 2, &["1", "1", ".24", ".86"]),
        (MB, 2, 1, &["3", "2"]),
        (MC, 2, 2, &["1", "0", "0", "1"]),
    ]);
    calc.press_keys(&result_keys(MD)).unwrap();
    let mut fresh = calc.clone();
    calc.press_keys(&format!("{} {} /", rcl(MB), rcl(MA)))
        .unwrap();
    assert!(calc.matrix(MA).is_lu());
    assert_elements(&calc, MD, &[0.935483871, 2.064516129]);
    let lu = calc.matrix(MA).clone();
    // Second division with the same A in LU form and another right-hand side.
    calc.press_keys(&result_keys(MB)).unwrap();
    calc.press_keys(&format!("{} {} /", rcl(MC), rcl(MA)))
        .unwrap();
    assert_eq!(calc.matrix(MA), &lu);
    // C ÷ A (B overwritten) is the inverse of A, and equals 1/x on the fresh calculator.
    fresh.press_keys(&result_keys(MB)).unwrap();
    fresh.press_keys(&format!("{} 1/x", rcl(MA))).unwrap();
    assert_eq!(calc.matrix(MB), fresh.matrix(MB));
    assert_elements(
        &calc,
        MB,
        &[1.387096774, -1.612903226, -0.3870967742, 1.612903226],
    );

    // A decomposition with a row interchange is reused as well.
    let mut calc = with(&[
        (MA, 2, 2, &["0", "1", "1", "2"]),
        (MB, 2, 1, &["1", "3"]),
        (MC, 2, 1, &["2", "5"]),
    ]);
    calc.press_keys(&result_keys(MD)).unwrap();
    calc.press_keys(&format!("{} {} /", rcl(MB), rcl(MA)))
        .unwrap();
    assert_eq!(elements(&calc, MD), [1.0, 1.0]);
    assert_eq!(calc.matrix(MA).pivots(), [1, 1]);
    calc.press_keys(&format!("{} {} /", rcl(MC), rcl(MA)))
        .unwrap();
    assert_eq!(elements(&calc, MD), [1.0, 2.0]);
    assert_eq!(calc.matrix(MA).pivots(), [1, 1]);
}

/// The pivot record travels with the LU flag: STO MATRIX copies it, and storing one
/// element, MATRIX 4, CHS, DIM and a fill drop it.
#[test]
fn lu_form_and_pivot_record_travel_together() {
    let mut calc = with(&[(MA, 2, 2, &["0", "1", "1", "2"])]);
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert_eq!(calc.matrix(MA).pivots(), [1, 1]);
    // STO MATRIX B copies the LU form; B then inverts like A.
    calc.press_keys(&format!("{} STO CHS ex", rcl(MA))).unwrap();
    assert_eq!(calc.matrix(MB), calc.matrix(MA));
    calc.press_keys(&format!("{} {} 1/x", result_keys(MC), rcl(MB)))
        .unwrap();
    assert_elements(&calc, MC, &[-2.0, 1.0, 1.0, 0.0]);
    // Storing in element (2, 2) drops the form (p. 144 stores through R0 and R1; check 60 in
    // docs/checks-round3.md); another element keeps it (checks 76 and 90 in
    // docs/checks-round4.md).
    let mut stored = calc.clone();
    stored.press_keys("2 STO 0 2 STO 1 7 STO ex").unwrap();
    assert!(!stored.matrix(MB).is_lu());
    assert!(stored.matrix(MB).pivots().is_empty());
    let mut stored = calc.clone();
    stored.press_keys("1 STO 0 2 STO 1 7 STO ex").unwrap();
    assert!(stored.matrix(MB).is_lu());
    assert_eq!(stored.matrix(MB).pivots(), [1, 1]);
    // Operations that write the elements of X clear the form.
    for keys in ["f CHS 4", "CHS"] {
        let mut copy = calc.clone();
        copy.press_keys(&format!("{} {keys}", rcl(MB))).unwrap();
        assert!(!copy.matrix(MB).is_lu(), "{keys}");
        assert!(copy.matrix(MB).pivots().is_empty(), "{keys}");
    }
    for keys in ["5 STO CHS ex", "2 ENTER 2 f SIN ex"] {
        let mut copy = calc.clone();
        copy.press_keys(keys).unwrap();
        assert!(!copy.matrix(MB).is_lu(), "{keys}");
        assert!(copy.matrix(MB).pivots().is_empty(), "{keys}");
    }
}

/// Check 60 in docs/checks-round3.md, measured on an original HP-15C (2026-12-12): storing
/// an element clears the LU flag of its matrix, so the
/// matrix is then inverted as an ordinary one. A is (1, 2), (3, 4), keyed in USER mode.
#[test]
fn storing_an_element_clears_the_lu_flag() {
    let mut calc = Calculator::new();
    calc.press_keys("2 ENTER 2 f SIN sqrt f CHS 1 f RCL 1 STO sqrt 2 STO sqrt 3 STO sqrt")
        .unwrap();
    calc.press_keys("4 STO sqrt f RCL").unwrap();
    assert_eq!(elements(&calc, MA), [1.0, 2.0, 3.0, 4.0]);
    calc.press_keys(&format!("{} {}", result_keys(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, "f CHS 9", "-2.0000");
    assert_display(&mut calc, &rcl(MB), "b--   2  2");
    // STO g B writes 0 into B(2,2), which held about 0.6667; the form is gone.
    assert_display(&mut calc, "0 ENTER 2 ENTER 2 STO g ex", "0.0000");
    assert_display(&mut calc, &rcl(MB), "b     2  2");
    // B is inverted as an ordinary matrix, into itself as the result matrix.
    assert_display(&mut calc, "1/x", "b     2  2");
    calc.press_keys(&rcl(MB)).unwrap();
    assert_display(&mut calc, "f CHS 9", "-0.7500");
}

/// Every kind of write to element (2, 2) clears the LU flag, and to any other element of a
/// 2 x 2 keeps it: STO arithmetic, x<>y, ISG and DSE (checks 76 and 90 in
/// docs/checks-round4.md, measured on an original HP-15C, 2026-12-13).
#[test]
fn every_element_write_clears_the_lu_flag_only_at_2_2() {
    let mut base = with(&[(MA, 2, 2, &["1", "2", "3", "4"])]);
    base.press_keys(&format!("{} {} f CHS 9", result_keys(MB), rcl(MA)))
        .unwrap();
    assert!(base.matrix(MB).is_lu());
    for keys in ["5 STO + ex", "f 4 ex", "f 6 ex", "f 5 ex"] {
        let mut calc = base.clone();
        calc.press_keys(&format!("2 STO 0 2 STO 1 {keys}")).unwrap();
        assert!(!calc.matrix(MB).is_lu(), "{keys}");
        assert!(calc.matrix(MB).pivots().is_empty(), "{keys}");
        for (row, column) in [(1, 2), (2, 1)] {
            let mut calc = base.clone();
            calc.press_keys(&format!("{row} STO 0 {column} STO 1 {keys}"))
                .unwrap();
            assert!(calc.matrix(MB).is_lu(), "{keys} at ({row}, {column})");
        }
    }
}

/// Scalar and matrix in either order for every operation (p. 152: the scalar is combined
/// with every element, in stack order, so `3 − A` is not `A − 3`).
#[test]
fn scalar_and_matrix_in_stack_order() {
    let base = with(&[(MA, 2, 2, &["1", "2", "4", "8"])]);
    let a = rcl(MA);
    // (keys, expected elements of the result matrix B)
    let cases = [
        (format!("{a} 3 +"), [4.0, 5.0, 7.0, 11.0]),
        (format!("3 {a} +"), [4.0, 5.0, 7.0, 11.0]),
        (format!("{a} 3 -"), [-2.0, -1.0, 1.0, 5.0]),
        (format!("3 {a} -"), [2.0, 1.0, -1.0, -5.0]),
        (format!("{a} 3 *"), [3.0, 6.0, 12.0, 24.0]),
        (format!("3 {a} *"), [3.0, 6.0, 12.0, 24.0]),
        (format!("{a} 4 /"), [0.25, 0.5, 1.0, 2.0]),
    ];
    for (keys, expected) in cases {
        let mut calc = base.clone();
        calc.press_keys(&result_keys(MB)).unwrap();
        calc.press_keys(&keys).unwrap();
        assert_eq!(calc.x_value(), B, "{keys}");
        assert_eq!(dims(&calc, MB), (2, 2));
        assert_elements(&calc, MB, &expected);
        assert_eq!(elements(&calc, MA), [1.0, 2.0, 4.0, 8.0], "{keys}");
        assert!(!calc.matrix(MB).is_lu());
    }
    // A scalar divided by a matrix is scalar × inverse (unverified), and leaves X alone
    // unless it is the result matrix.
    let mut calc = with(&[(MA, 2, 2, &["2", "3", "1", "1"])]);
    calc.press_keys(&result_keys(MB)).unwrap();
    calc.press_keys(&format!("2 {}", rcl(MA))).unwrap();
    assert_display(&mut calc, "/", "b     2  2");
    assert_elements(&calc, MB, &[-2.0, 6.0, 2.0, -4.0]);
    assert!(!calc.matrix(MA).is_lu());
}

/// The result matrix may be X or Y for + and −, the matrix for a scalar and Y for ÷.
#[test]
fn result_matrix_aliasing_that_is_allowed() {
    let ab = |spec: &str| {
        let mut calc = with(&[
            (MA, 2, 2, &["2", "1", "1", "3"]),
            (MB, 2, 2, &["20", "10", "10", "30"]),
        ]);
        calc.press_keys(&format!("{spec} {} {}", rcl(MB), rcl(MA)))
            .unwrap();
        calc
    };
    // R = X.
    let mut calc = ab(&result_keys(MA));
    calc.press_keys("-").unwrap();
    assert_eq!(calc.x_value(), A);
    assert_eq!(elements(&calc, MA), [18.0, 9.0, 9.0, 27.0]);
    // R = Y.
    let mut calc = ab(&result_keys(MB));
    calc.press_keys("+").unwrap();
    assert_eq!(elements(&calc, MB), [22.0, 11.0, 11.0, 33.0]);
    assert_eq!(elements(&calc, MA), [2.0, 1.0, 1.0, 3.0]);
    // Y ÷ X with R = Y: B ÷ A is A⁻¹B, stored in B.
    let mut calc = ab(&result_keys(MB));
    calc.press_keys("/").unwrap();
    assert_elements(&calc, MB, &[10.0, 0.0, 0.0, 10.0]);
}

/// Matrix product Y·X, with R neither X nor Y (p. 154).
#[test]
fn matrix_product() {
    let mut calc = with(&[
        (MA, 2, 3, &["1", "2", "3", "4", "5", "9"]),
        (MB, 3, 2, &["1", "4", "2", "5", "3", "9"]),
    ]);
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MA), rcl(MB)))
        .unwrap();
    assert_display(&mut calc, "*", "C     2  2");
    assert_eq!(elements(&calc, MC), [14.0, 41.0, 41.0, 122.0]);
    // A matrix times itself is fine when R is another matrix.
    calc.press_keys(&result_keys(MD)).unwrap();
    calc.press_keys(&format!("{} {}", rcl(MC), rcl(MC)))
        .unwrap();
    assert_display(&mut calc, "*", "d     2  2");
    assert_eq!(elements(&calc, MD), [1877.0, 5576.0, 5576.0, 16565.0]);
    // B·A is 3×3.
    calc.press_keys(&result_keys(MC)).unwrap();
    calc.press_keys(&format!("{} {} *", rcl(MB), rcl(MA)))
        .unwrap();
    assert_eq!(dims(&calc, MC), (3, 3));
    assert_eq!(
        elements(&calc, MC),
        [17.0, 22.0, 39.0, 22.0, 29.0, 51.0, 39.0, 51.0, 90.0]
    );
}

/// CHS negates every element in place and clears the LU flag; the stack and LASTx are
/// untouched (p. 148). While a number is being keyed in, CHS still changes its sign.
#[test]
fn chs_on_a_matrix() {
    let mut calc = with(&[(MA, 2, 2, &["2", "3", "1", "1"])]);
    calc.press_keys("4 ENTER 5").unwrap();
    // Put A in LU form first, then recall it.
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert!(calc.matrix(MA).is_lu());
    calc.press_keys(&format!("7 {}", rcl(MA))).unwrap();
    let before = (stack(&calc), calc.last_x_value());
    assert_display(&mut calc, "CHS", "A     2  2");
    assert_eq!((stack(&calc), calc.last_x_value()), before);
    assert_elements(&calc, MA, &[-2.0, -3.0, -0.5, 0.5]);
    assert!(!calc.matrix(MA).is_lu());
    assert!(calc.matrix(MA).pivots().is_empty());
    // CHS on a number being entered is the usual sign change.
    assert_display(&mut calc, "5", "5");
    assert_display(&mut calc, "CHS", "-5");
    assert_eq!(calc.x().to_f64(), -5.0);
}

/// Checks 56 and 68 in docs/checks-round3.md, measured on an original HP-15C
/// (2026-12-12): from a Continuous Memory reset, with C the result matrix, a 0 × 0
/// matrix is no error by itself and the operations work as on an empty matrix. Only the
/// listed operations were measured; the other 0 × 0 cases (MATRIX 2, 3, 5 and 6, Py,x,
/// Cy,x, CHS, and the scalar + and - and ÷ and the scalar × with the scalar first) are
/// *unverified*. The check starts from `2 ENTER 2 f DIM A`, which dimensions A and
/// leaves B and C 0 × 0.
#[test]
fn zero_by_zero_matrices_work_as_empty_matrices() {
    let b = rcl(MB);
    let new_calc = || {
        let mut calc = Calculator::new();
        calc.press_keys("2 ENTER 2 f SIN sqrt").unwrap();
        calc
    };
    let cases = [
        (format!("{b} ENTER +"), "C     0  0"),
        (format!("{b} 1/x"), "C     0  0"),
        (format!("{b} f CHS 9"), "1.0000"),
        (format!("{b} 2 *"), "C     0  0"),
        (format!("{b} ENTER *"), "C     0  0"),
        (format!("{b} ENTER /"), "C     0  0"),
        (format!("{b} f CHS 4"), "b     0  0"),
    ];
    for (keys, shown) in cases {
        let mut calc = new_calc();
        calc.press_keys(&result_keys(MC)).unwrap();
        assert_display(&mut calc, &keys, shown);
        assert!(!calc.matrix(MC).is_lu(), "{keys}");
        assert!(!calc.matrix(MB).is_lu(), "{keys}");
        assert!(calc.matrix(MB).is_empty() && calc.matrix(MC).is_empty());
    }
    // The norms of a 0 x 0 matrix are 0.
    for keys in ["f CHS 7", "f CHS 8"] {
        let mut calc = new_calc();
        calc.press_keys(&format!("{} {b}", result_keys(MC)))
            .unwrap();
        assert_display(&mut calc, keys, "0.0000");
    }
    // The dimensions still have to conform: 2 x 2 times 0 x 0 is Error 11.
    let mut calc = with(&[(MA, 2, 2, &["1", "2", "3", "4"])]);
    calc.press_keys(&format!("{} {} {b}", result_keys(MC), rcl(MA)))
        .unwrap();
    assert_fails(&mut calc, "*", 11);
    // The other operations on a 0 x 0 matrix leave a 0 x 0 matrix (*unverified*).
    for keys in [PYX, CYX, MATRIX_2, MATRIX_3] {
        let mut calc = new_calc();
        assert_display(&mut calc, &format!("{b} {keys}"), "b     0  0");
    }
    let mut calc = new_calc();
    calc.press_keys(&result_keys(MC)).unwrap();
    assert_display(&mut calc, &format!("{b} ENTER f CHS 5"), "C     0  0");
}

/// A calculator for the error tests: A 2×3, B 3×2, C 2×2, D 2×2 in LU form, and E left
/// 0 × 0.
fn error_bed() -> Calculator {
    let mut calc = with(&[
        (MA, 2, 3, &["1", "2", "3", "4", "5", "6"]),
        (MB, 3, 2, &["1", "2", "3", "4", "5", "6"]),
        (MC, 2, 2, &["2", "3", "1", "1"]),
    ]);
    calc.press_keys(&format!("{} {} f CHS 9", result_keys(MD), rcl(MC)))
        .unwrap();
    assert!(calc.matrix(MD).is_lu());
    calc
}

/// Every condition of Appendix A (p. 208) that the matrix operations check is Error 11,
/// and nothing changes: not an element, an LU flag, the stack or LASTx.
#[test]
fn improper_matrix_arguments_are_error_11() {
    let (a, b, c, e) = (rcl(MA), rcl(MB), rcl(MC), rcl(MatrixName::E));
    // (result matrix, keys that set up the stack, the operation)
    let cases: Vec<(MatrixName, String, &str)> = vec![
        // Sizes that do not fit.
        (MD, format!("{a} {c}"), "+"),
        (MD, format!("{c} {a}"), "-"),
        (MD, format!("{a} {a}"), "*"),
        (MD, format!("{c} {b}"), "*"),
        (MD, format!("{b} {c}"), "/"),
        (MD, format!("{a} {b}"), "/"),
        (MD, format!("2 {a}"), "/"),
        (MD, a.clone(), "1/x"),
        (MD, format!("{a} {b}"), "f CHS 5"),
        (MD, format!("{a} {a}"), "f CHS 6"),
        (MD, format!("{b} {a}"), "f CHS 6"),
        (MD, a.clone(), "f CHS 9"),
        // R is X or Y where that is not allowed.
        (MB, format!("{a} {b}"), "*"),
        (MA, format!("{a} {b}"), "*"),
        (MC, format!("{a} {c}"), "/"),
        (MC, format!("{a} {c}"), "f CHS 5"),
        (MA, format!("{a} {c}"), "f CHS 5"),
        (MC, format!("{c} {c}"), "f CHS 6"),
        (MA, format!("{a} {b}"), "f CHS 6"),
        (MB, format!("{a} {b}"), "f CHS 6"),
        // A number where a matrix is needed.
        (MD, "5".to_string(), "f CHS 4"),
        (MD, format!("5 {a}"), "f CHS 5"),
        (MD, format!("{a} 5"), "f CHS 5"),
        (MD, format!("5 {a}"), "f CHS 6"),
        (MD, format!("{a} 5"), "f CHS 6"),
        (MD, "5".to_string(), "f CHS 9"),
        // A 0 × 0 matrix whose dimensions do not conform, or the 0 × 0 matrix to take the
        // residual in (a 0 × 0 argument alone is not an error, see
        // `zero_by_zero_matrices_work_as_empty_matrices`).
        (MD, format!("{c} {e}"), "*"),
        (MatrixName::E, format!("{c} {c}"), "f CHS 6"),
    ];
    for (r, setup, keys) in cases {
        let mut calc = error_bed();
        calc.press_keys(&format!("{} {setup}", result_keys(r)))
            .unwrap();
        assert_fails(&mut calc, keys, 11);
        // The same case with a stack in Z and T and LASTx set.
        let mut calc = error_bed();
        calc.press_keys(&format!("7 ENTER 8 + {} {setup}", result_keys(r)))
            .unwrap();
        assert_fails(&mut calc, keys, 11);
    }
}

/// A result matrix that does not fit in the pool is Error 10, after the checks for
/// Error 11 and before a division by zero, and nothing changes: in particular ÷ leaves X
/// undecomposed (Appendix A, p. 208).
#[test]
fn result_matrix_that_does_not_fit_is_error_10() {
    // Power-up: 46 registers are free. Each case fills the matrices with 2.
    let filled = |spec: &[(MatrixName, u32, u32)]| {
        let mut calc = Calculator::new();
        for &(name, rows, cols) in spec {
            calc.press_keys(&dim_keys(rows, cols, letter(name)))
                .unwrap();
            calc.press_keys(&format!("2 STO CHS {}", letter(name)))
                .unwrap();
        }
        calc
    };
    let (a, b) = (rcl(MA), rcl(MB));
    type Sizes = Vec<(MatrixName, u32, u32)>;
    let cases: Vec<(Sizes, String, &str)> = vec![
        (vec![(MA, 4, 4), (MB, 4, 4)], format!("{a} {b}"), "+"),
        (vec![(MA, 4, 4), (MB, 4, 4)], format!("{a} {b}"), "-"),
        (vec![(MA, 5, 5)], format!("{a} 1"), "+"),
        (vec![(MA, 5, 5)], format!("3 {a}"), "-"),
        (vec![(MA, 5, 5)], format!("{a} 3"), "*"),
        (vec![(MA, 4, 4), (MB, 4, 4)], format!("{a} {b}"), "*"),
        (vec![(MA, 4, 4), (MB, 4, 6)], format!("{b} {a}"), "/"),
        (vec![(MA, 5, 5)], format!("{a} 2"), "/"),
        (vec![(MA, 5, 5)], format!("2 {a}"), "/"),
        (vec![(MA, 5, 5)], a.clone(), "1/x"),
        (vec![(MA, 4, 4), (MB, 4, 4)], format!("{a} {b}"), "f CHS 5"),
        (vec![(MA, 5, 5)], a.clone(), "f CHS 9"),
        // Error 10 comes before the division by zero.
        (vec![(MA, 5, 5)], format!("{a} 0"), "/"),
    ];
    for (spec, setup, keys) in cases {
        // The result matrix is C, which is 0 × 0 and takes the elements of the product.
        let mut calc = filled(&spec);
        calc.press_keys(&format!("{} {setup}", result_keys(MC)))
            .unwrap();
        assert_fails(&mut calc, keys, 10);
    }
    // MATRIX 4 never needs room: it only changes the shape.
    let mut calc = filled(&[(MA, 2, 23)]);
    calc.press_keys(&rcl(MA)).unwrap();
    assert_display(&mut calc, "f CHS 4", "A    23  2");
    // Error 11 is reported before Error 10: B is 2×8 and A 4×4, and C would not fit.
    let mut calc = filled(&[(MA, 4, 4), (MB, 2, 8)]);
    calc.press_keys(&format!("{} {a} {b}", result_keys(MC)))
        .unwrap();
    assert_fails(&mut calc, "+", 11);
    // R may be one of the arguments, which then needs no new room: A, B and C would need
    // 16 + 16 + 16 = 48 > 46, but A itself can hold the sum.
    let mut calc = filled(&[(MA, 4, 4), (MB, 4, 4)]);
    calc.press_keys(&format!("{} {a} {b} +", result_keys(MA)))
        .unwrap();
    assert_eq!(elements(&calc, MA), [4.0; 16]);
}

/// Dividing a matrix by zero is Error 0, after the other checks, and changes nothing.
/// Inverting the LU form of a singular matrix is not: its zero pivot was replaced, and no
/// key sequence can put a zero on the diagonal of an LU form, since storing an element
/// clears the form.
#[test]
fn division_by_zero_is_error_0() {
    let mut calc = with(&[(MA, 2, 2, &["1", "2", "3", "4"])]);
    calc.press_keys(&format!("{} 0", rcl(MA))).unwrap();
    assert_fails(&mut calc, "/", 0);
    // A matrix of zeros divided by 0 as well.
    let mut calc = with(&[(MA, 2, 2, &["0", "0", "0", "0"])]);
    calc.press_keys(&format!("{} 0", rcl(MA))).unwrap();
    assert_fails(&mut calc, "/", 0);
    // Zero divided by a matrix is not a division by zero: it is zero times the inverse.
    let mut calc = with(&[(MA, 2, 2, &["2", "3", "1", "1"])]);
    calc.press_keys(&format!("{} 0 {} /", result_keys(MB), rcl(MA)))
        .unwrap();
    assert_eq!(elements(&calc, MB), [0.0; 4]);
    let mut calc = with(&[(MA, 2, 2, &["1", "2", "2", "4"])]);
    calc.press_keys(&result_keys(MB)).unwrap();
    calc.press_keys(&format!("{} f CHS 9", rcl(MA))).unwrap();
    assert!(calc.matrix(MB).is_lu());
    calc.press_keys(&rcl(MB)).unwrap();
    assert_display(&mut calc, "1/x", "b     2  2");
}

/// MATRIX 6: R − YX with one rounding per element, R keeping its size and losing its LU
/// flag.
#[test]
fn residual() {
    let mut calc = with(&[
        (MA, 2, 2, &["1", "2", "3", "4"]),
        (MB, 2, 2, &["5", "6", "7", "8"]),
        (MC, 2, 2, &["20", "22", "43", "53"]),
    ]);
    // D holds the LU decomposition of C, and is the result matrix.
    calc.press_keys(&format!("{} {} f CHS 9", result_keys(MD), rcl(MC)))
        .unwrap();
    assert!(calc.matrix(MD).is_lu());
    let before = elements(&calc, MD);
    calc.press_keys(&format!("{} {}", rcl(MA), rcl(MB)))
        .unwrap();
    assert_display(&mut calc, "f CHS 6", "d     2  2");
    // AB is [[19, 22], [43, 50]].
    let product = [19.0, 22.0, 43.0, 50.0];
    let expected: Vec<f64> = before.iter().zip(product).map(|(r, p)| r - p).collect();
    assert_elements(&calc, MD, &expected);
    assert!(!calc.matrix(MD).is_lu());
    assert!(calc.matrix(MD).pivots().is_empty());
    assert_eq!(calc.last_x_value(), B);
    assert_eq!(calc.x_value(), Value::Matrix(MD));
    // A and B are unchanged.
    assert_eq!(elements(&calc, MA), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(elements(&calc, MB), [5.0, 6.0, 7.0, 8.0]);
}

/// The residual keeps 13 digits until its final rounding. 1.000000002 − 1.000000001² is
/// −1E-18 exactly, but the firmware truncates the product to 1.000000002000 (the HP-15C
/// ROM in a simulator, 2026-12-14), so the residual is 0.
#[test]
fn residual_uses_a_13_digit_product() {
    let mut calc = with(&[
        (MA, 1, 1, &["1.000000001"]),
        (MB, 1, 1, &["1.000000001"]),
        (MC, 1, 1, &["1.000000002"]),
    ]);
    calc.press_keys(&format!(
        "{} {} {} f CHS 6",
        result_keys(MC),
        rcl(MA),
        rcl(MB)
    ))
    .unwrap();
    assert_eq!(elements(&calc, MC), [0.0]);
    // The ordinary product of the same matrices is rounded to 10 digits.
    calc.press_keys(&format!("{} {} {} *", result_keys(MD), rcl(MA), rcl(MB)))
        .unwrap();
    assert_eq!(elements(&calc, MD), [1.000000002]);
}

/// MATRIX 7 and 8: the row norm and the Frobenius norm replace the descriptor in X, and
/// LASTx takes the descriptor (p. 177).
#[test]
fn norms() {
    let mut calc = with(&[(MA, 2, 3, &["1", "-2", "3", "4", "5", "-9"])]);
    calc.press_keys("1 ENTER 2 ENTER 3 ENTER").unwrap();
    calc.press_keys(&rcl(MA)).unwrap();
    let before = stack(&calc);
    assert_display(&mut calc, "f CHS 7", "18.0000");
    assert_eq!(calc.last_x_value(), A);
    assert_eq!(stack(&calc)[1..], before[1..]);
    // The Frobenius norm is √136.
    calc.press_keys(&rcl(MA)).unwrap();
    let before = stack(&calc);
    assert_display(&mut calc, "f CHS 8", "11.6619");
    assert_eq!(calc.x().to_string(), "1.166190379E1");
    assert_eq!(calc.last_x_value(), A);
    assert_eq!(stack(&calc)[1..], before[1..]);
    // The matrix itself is not touched.
    assert_eq!(elements(&calc, MA), [1.0, -2.0, 3.0, 4.0, 5.0, -9.0]);

    // The squares of 64 elements of 1E60 are outside the range of a number; the norm is
    // 8E60. The row norm is 8 × 1E60 too.
    let mut calc = Calculator::new();
    calc.press_keys("1 f SIN COS").unwrap();
    calc.press_keys(&dim_keys(8, 8, "sqrt")).unwrap();
    calc.press_keys("1 EEX 6 0 STO CHS sqrt").unwrap();
    calc.press_keys(&rcl(MA)).unwrap();
    calc.press_keys("f CHS 8").unwrap();
    assert_eq!(calc.x().to_f64(), 8e60);
    calc.press_keys(&rcl(MA)).unwrap();
    calc.press_keys("f CHS 7").unwrap();
    assert_eq!(calc.x().to_f64(), 8e60);
    assert!(!calc.display().blinking);

    // A norm that overflows clamps and sets flag 9.
    let mut calc = with(&[(MA, 1, 2, &["9E99", "9E99"])]);
    calc.press_keys(&format!("{} f CHS 7", rcl(MA))).unwrap();
    assert_eq!(calc.x().to_f64(), 9.999999999e99);
    assert!(calc.display().blinking);
}

/// With a number in X, MATRIX 7 and 8 are not errors: LASTx takes X, X stays, and a
/// running program skips its next line; a descriptor does not skip (p. 177).
#[test]
fn norms_skip_the_next_line_with_a_number() {
    for digit in [7, 8] {
        let mut calc = with(&[(MA, 2, 2, &["1", "2", "3", "4"])]);
        // From the keyboard: nothing else happens.
        calc.press_keys("3 ENTER 5").unwrap();
        let before = stack(&calc);
        assert_display(&mut calc, &format!("f CHS {digit}"), "5.0000");
        assert_eq!(calc.last_x_value(), num(5.0));
        assert_eq!(stack(&calc), before);

        // Program: MATRIX n, then the line 9.
        calc.press_keys("g R/S f RDN").unwrap();
        calc.press_keys(&format!("f CHS {digit} 9 g R/S")).unwrap();
        assert_eq!(calc.program_lines().len(), 2);
        // A number in X: the 9 is skipped.
        calc.press_keys("4").unwrap();
        run_program(&mut calc);
        assert_eq!(calc.x().to_f64(), 4.0);
        // A descriptor in X: the 9 runs.
        calc.press_keys(&rcl(MA)).unwrap();
        run_program(&mut calc);
        assert_eq!(calc.x().to_f64(), 9.0);
        let norm = if digit == 7 { 7.0 } else { 30f64.sqrt() };
        assert!((calc.y().to_f64() - norm).abs() < 1e-9, "{}", calc.y());
        assert_eq!(calc.last_x_value(), A);
    }
}

/// The imaginary stack as `[x, y, z, t, last_x]`.
fn imaginary(calc: &Calculator) -> [f64; 5] {
    let i = calc.imaginary_stack().expect("complex mode is on");
    [
        i.x().to_f64(),
        i.y().to_f64(),
        i.z().to_f64(),
        i.t().to_f64(),
        i.last_x().to_f64(),
    ]
}

/// How an operation moves the stack.
#[derive(Clone, Copy, Debug)]
enum Effect {
    /// Like a two-number function: LASTx ← X, X ← R, Y ← Z, Z ← T.
    Binary,
    /// LASTx ← X, X ← R, Y Z T unchanged.
    Reciprocal,
    /// LASTx ← X, X ← a number, Y Z T unchanged.
    Number,
    /// Nothing changes.
    Keep,
}

/// What each kind of operation does to the stack and LASTx (pp. 174-175): two-argument
/// operations that store in R drop the stack, 1/x and the norms and determinant replace
/// X, and CHS and MATRIX 4 touch nothing. In complex mode the imaginary stack follows the
/// real one as for the corresponding real function, and the lift stays enabled.
#[test]
fn stack_and_lastx_effects() {
    let (a, b) = (rcl(MA), rcl(MB));
    let cases: Vec<(String, &str, Effect)> = vec![
        (format!("{b} {a}"), "+", Effect::Binary),
        (format!("{b} {a}"), "-", Effect::Binary),
        (format!("{b} {a}"), "*", Effect::Binary),
        (format!("{b} {a}"), "/", Effect::Binary),
        (format!("{b} {a}"), "f CHS 5", Effect::Binary),
        (format!("{b} {a}"), "f CHS 6", Effect::Binary),
        (format!("{b} 5"), "+", Effect::Binary),
        (format!("5 {b}"), "-", Effect::Binary),
        (format!("{b} 5"), "/", Effect::Binary),
        (format!("5 {a}"), "/", Effect::Binary),
        (a.clone(), "1/x", Effect::Reciprocal),
        (a.clone(), "f CHS 7", Effect::Number),
        (a.clone(), "f CHS 8", Effect::Number),
        (a.clone(), "f CHS 9", Effect::Number),
        (a.clone(), "CHS", Effect::Keep),
        (a.clone(), "f CHS 4", Effect::Keep),
    ];
    for complex in [false, true] {
        let mut base = with(&[
            (MA, 2, 2, &["2", "3", "1", "1"]),
            (MB, 2, 2, &["1", "2", "3", "5"]),
        ]);
        base.press_keys(&dim_keys(2, 2, "10x")).unwrap();
        base.press_keys(&result_keys(MC)).unwrap();
        if complex {
            // Real stack 4 3 2 1 and an imaginary stack that is not all zero.
            base.press_keys("g 4 8 1 ENTER 2 f TAN 3 ENTER 4 f TAN")
                .unwrap();
            assert!(imaginary(&base)[1..4].iter().any(|v| *v != 0.0));
        }
        base.press_keys("1 ENTER 2 ENTER 3 ENTER 4").unwrap();
        for (operands, op, effect) in &cases {
            let mut calc = base.clone();
            calc.press_keys(operands).unwrap();
            let (re, im, last) = (
                stack(&calc),
                complex.then(|| imaginary(&calc)),
                calc.last_x_value(),
            );
            calc.press_keys(op).unwrap();
            let after = stack(&calc);
            let c = Value::Matrix(MC);
            let context = format!("{operands} {op} (complex: {complex})");
            match effect {
                Effect::Binary => {
                    assert_eq!(after, [c, re[2], re[3], re[3]], "{context}");
                    assert_eq!(calc.last_x_value(), re[0], "{context}");
                }
                Effect::Reciprocal => {
                    assert_eq!(after, [c, re[1], re[2], re[3]], "{context}");
                    assert_eq!(calc.last_x_value(), re[0], "{context}");
                }
                Effect::Number => {
                    assert!(after[0].as_number().is_some(), "{context}");
                    assert_eq!(after[1..], re[1..], "{context}");
                    assert_eq!(calc.last_x_value(), re[0], "{context}");
                }
                Effect::Keep => {
                    assert_eq!(after, re, "{context}");
                    assert_eq!(calc.last_x_value(), last, "{context}");
                }
            }
            if let Some(i) = im {
                let expected = match effect {
                    Effect::Binary => [i[1], i[2], i[3], i[3], i[0]],
                    Effect::Reciprocal | Effect::Number => [i[0], i[1], i[2], i[3], i[0]],
                    Effect::Keep => i,
                };
                assert_eq!(imaginary(&calc), expected, "imaginary stack, {context}");
            }
            // Stack lift stays enabled: the next number goes above the result.
            calc.press_keys("6").unwrap();
            assert_eq!(calc.x(), Real::from_scaled(false, 6, 0), "{context}");
            assert_eq!(calc.y_value(), after[0], "{context}");
        }
    }
}

/// An element result beyond 9.999999999E99 clamps and sets flag 9, for every operation
/// that computes elements. A is [[9E99]].
#[test]
fn overflow_clamps_and_sets_flag_9() {
    let clamp = 9.999999999e99;
    let (a, b) = (rcl(MA), rcl(MB));
    // (value of B, keys, the clamped element of C)
    let cases = [
        ("9E99", format!("{a} {b} +"), clamp),
        ("-9E99", format!("{a} {b} -"), clamp),
        ("9E99", format!("{a} 2 *"), clamp),
        ("9E99", format!("{a} 1 EEX CHS 1 /"), clamp),
        ("9E99", format!("{a} {b} *"), clamp),
        ("9E99", format!("{a} {b} f CHS 5"), clamp),
        ("9E99", format!("{a} {b} f CHS 6"), -clamp),
    ];
    for (b_value, keys, expected) in cases {
        let mut calc = with(&[(MA, 1, 1, &["9E99"]), (MB, 1, 1, &[b_value])]);
        calc.press_keys(&format!("{} {}", dim_keys(1, 1, "10x"), result_keys(MC)))
            .unwrap();
        assert!(!calc.display().blinking);
        calc.press_keys(&keys).unwrap();
        assert_eq!(elements(&calc, MC), [expected], "{keys}");
        assert!(calc.display().blinking, "flag 9 after {keys}");
    }
    // A scalar over a 1×1 matrix: 20 / 1E-99 is 2E100.
    let mut calc = with(&[(MA, 1, 1, &["1E-99"])]);
    calc.press_keys(&format!("{} 2 0 {} /", result_keys(MB), rcl(MA)))
        .unwrap();
    assert_eq!(elements(&calc, MB), [clamp]);
    assert!(calc.display().blinking);
}

/// The same matrix in Y and X: Y's original elements are used, so R gets the identity,
/// and then X is in LU form.
#[test]
fn a_divided_by_a() {
    let mut calc = with(&[(MA, 2, 2, &["2", "1", "1", "3"])]);
    calc.press_keys(&format!("{} {} {} /", result_keys(MB), rcl(MA), rcl(MA)))
        .unwrap();
    assert_elements(&calc, MB, &[1.0, 0.0, 0.0, 1.0]);
    assert!(calc.matrix(MA).is_lu());
}

// ---------------------------------------------------------------------------------------
// Complex matrices: Py,x, Cy,x and MATRIX 2 and 3 (pp. 160 to 172, Appendix A p. 208)
// ---------------------------------------------------------------------------------------

/// Py,x is `f +` and Cy,x is `g +`; MATRIX 2 and 3 are `f CHS 2` and `f CHS 3`.
const PYX: &str = "f +";
const CYX: &str = "g +";
const MATRIX_2: &str = "f CHS 2";
const MATRIX_3: &str = "f CHS 3";

/// Py,x turns ZC into ZP and Cy,x back (p. 163): A is 2×4 and becomes 4×2.
#[test]
fn py_x_and_cy_x_p163() {
    let zc = [4.0, 3.0, 7.0, -2.0, 1.0, 5.0, 3.0, 8.0];
    let mut calc = with(&[(MA, 2, 4, &["4", "3", "7", "-2", "1", "5", "3", "8"])]);
    assert_display(&mut calc, &rcl(MA), "A     2  4");
    assert_display(&mut calc, PYX, "A     4  2");
    assert_eq!(dims(&calc, MA), (4, 2));
    assert_elements(&calc, MA, &[4.0, 7.0, 1.0, 3.0, 3.0, -2.0, 5.0, 8.0]);
    assert_display(&mut calc, CYX, "A     2  4");
    assert_eq!(dims(&calc, MA), (2, 4));
    assert_elements(&calc, MA, &zc);
}

/// MATRIX 2 and 3 on the ZP of p. 164: [[1, 6], [4, 5]] and back.
#[test]
fn matrix_2_and_3_p164() {
    let mut calc = with(&[(MA, 2, 2, &["1", "6", "4", "5"])]);
    calc.press_keys(&rcl(MA)).unwrap();
    assert_display(&mut calc, MATRIX_2, "A     2  4");
    assert_elements(&calc, MA, &[1.0, 6.0, -4.0, -5.0, 4.0, 5.0, 1.0, 6.0]);
    assert_display(&mut calc, MATRIX_3, "A     2  2");
    assert_elements(&calc, MA, &[1.0, 6.0, 4.0, 5.0]);
}

/// The element at the position of the `n`-th `RCL` of matrix `name` in USER mode, with
/// MATRIX 1 and USER toggled around it. Used to read elements as the display shows them.
#[track_caller]
fn assert_shown(calc: &mut Calculator, name: MatrixName, shown: &[&str]) {
    calc.press_keys("f CHS 1 f RCL").unwrap();
    for text in shown {
        assert_display(calc, &format!("RCL {}", letter(name)), text);
    }
    calc.press_keys("f RCL").unwrap();
}

/// The inverse of a complex matrix, pp. 165 to 166, and the product ZZ⁻¹, p. 167.
#[test]
fn complex_inverse_and_product_pp165_to_167() {
    let mut calc = with(&[(MA, 2, 4, &["4", "3", "7", "-2", "1", "5", "3", "8"])]);
    calc.press_keys(&format!("{} {}", rcl(MA), PYX)).unwrap();
    assert_display(&mut calc, MATRIX_2, "A     4  4");
    calc.press_keys(&result_keys(MB)).unwrap();
    assert_display(&mut calc, "1/x", "b     4  4");
    assert_display(&mut calc, MATRIX_3, "b     4  2");
    // The real part of Z⁻¹ above its imaginary part, in FIX 4.
    calc.press_keys("f 7 4").unwrap();
    assert_shown(
        &mut calc,
        MB,
        &[
            "-0.0254", "0.2420", "-0.0122", "-0.1017", "-0.2829", "-0.0022", "0.1691", "-0.1315",
        ],
    );

    // ZZ⁻¹: the Handbook's residuals (−2.85E−10 and so on) come from the calculator's
    // own rounding, so only the closeness to the identity's ZP is checked.
    assert_display(&mut calc, &rcl(MA), "A     4  4");
    assert_display(&mut calc, &rcl(MB), "b     4  2");
    calc.press_keys(&result_keys(MC)).unwrap();
    assert_display(&mut calc, "*", "C     4  2");
    let c = elements(&calc, MC);
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    for (got, want) in c.iter().zip(identity) {
        assert!((got - want).abs() < 1e-9, "{c:?}");
    }
}

/// Solving a complex system, pp. 169 to 171: A is 4×2 (ZP), B is 4×1 (ZP).
#[test]
fn complex_system_pp169_to_171() {
    let mut calc = with(&[
        (
            MA,
            4,
            2,
            &["10", "0", "0", "0", "200", "-200", "-200", "170"],
        ),
        (MB, 4, 1, &["5", "0", "0", "0"]),
    ]);
    calc.press_keys(&format!("{} {}", rcl(MB), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, MATRIX_2, "A     4  4");
    calc.press_keys(&result_keys(MC)).unwrap();
    assert_display(&mut calc, "/", "C     4  1");
    assert_display(&mut calc, CYX, "C     2  2");
    calc.press_keys("f 7 4").unwrap();
    assert_shown(&mut calc, MC, &["0.0372", "0.1311", "0.0437", "0.1543"]);
}

/// The Error 11 cases: an odd column count for Py,x and MATRIX 3, an odd row count for
/// Cy,x and MATRIX 2 (Appendix A, p. 208), and a number in X for MATRIX 2 and 3.
/// `assert_fails` checks that nothing changes.
#[test]
fn complex_transforms_error_11() {
    // (rows, columns, keys)
    let odd = [
        (2, 3, PYX),
        (2, 3, MATRIX_3),
        (3, 2, CYX),
        (3, 2, MATRIX_2),
        (3, 3, PYX),
        (3, 3, CYX),
        (1, 1, MATRIX_2),
    ];
    for (rows, cols, keys) in odd {
        // Numbers below the descriptor, a result matrix and something in LASTx.
        let mut calc = with_a(rows, cols);
        calc.press_keys(&format!("{} 3 ENTER 4 ENTER 5 ENTER", result_keys(MB)))
            .unwrap();
        calc.press_keys(&rcl(MA)).unwrap();
        assert_fails(&mut calc, keys, 11);
    }
    // A number in X with MATRIX 2 and 3.
    for keys in [MATRIX_2, MATRIX_3] {
        let mut calc = with_a(2, 2);
        calc.press_keys("5").unwrap();
        assert_fails(&mut calc, keys, 11);
    }
    // A matrix in LU form keeps its LU flag and pivot record on an error.
    let mut calc = with(&[(MA, 3, 3, &["2", "1", "1", "1", "3", "2", "1", "0", "0"])]);
    calc.press_keys(&format!("{} {} f CHS 9", result_keys(MA), rcl(MA)))
        .unwrap();
    assert!(calc.matrix(MA).is_lu());
    calc.press_keys(&rcl(MA)).unwrap();
    assert_fails(&mut calc, PYX, 11);
    assert!(calc.matrix(MA).is_lu());
}

/// MATRIX 2 doubles the elements, so it needs room for them (Error 10). Power-up has 46
/// registers free: a 4×5 ZP (20 elements) fits doubled, a 4×6 (24) does not.
#[test]
fn matrix_2_error_10() {
    let mut calc = with_a(4, 6);
    calc.press_keys(&rcl(MA)).unwrap();
    assert_fails(&mut calc, MATRIX_2, 10);
    assert_eq!(dims(&calc, MA), (4, 6));

    let mut calc = with_a(4, 5);
    calc.press_keys(&rcl(MA)).unwrap();
    assert_display(&mut calc, MATRIX_2, "A     4 10");

    // Other matrices count against the pool: with B at 10 elements, A at 4×4 doubles to
    // 32 and fits (42 in all); at 4×5 it does not (20 more).
    let mut calc = with_a(4, 4);
    calc.press_keys(&dim_keys(5, 2, "ex")).unwrap();
    calc.press_keys(&rcl(MA)).unwrap();
    assert_display(&mut calc, MATRIX_2, "A     4  8");
    let mut calc = with_a(4, 5);
    calc.press_keys(&dim_keys(5, 2, "ex")).unwrap();
    calc.press_keys(&rcl(MA)).unwrap();
    assert_fails(&mut calc, MATRIX_2, 10);
}

/// The stack, LASTx, the result matrix, the other matrices and the imaginary stack are
/// unchanged, with and without complex mode; the LU flag and pivot record are cleared;
/// the result matrix keeps its elements.
#[test]
fn complex_transforms_leave_the_stack_alone() {
    for complex in [false, true] {
        for keys in [PYX, CYX, MATRIX_2, MATRIX_3] {
            let mut calc = with(&[
                (MA, 2, 2, &["2", "1", "1", "3"]),
                (MB, 2, 2, &["7", "8", "9", "6"]),
            ]);
            // A into LU form (MATRIX 9 stores it in the result matrix, here A itself).
            calc.press_keys(&format!("{} {} f CHS 9", result_keys(MA), rcl(MA)))
                .unwrap();
            assert!(calc.matrix(MA).is_lu());
            calc.press_keys(&result_keys(MB)).unwrap();
            if complex {
                calc.press_keys("g 4 8 1 ENTER 2 f TAN").unwrap();
            }
            calc.press_keys("5 ENTER 6 ENTER 7 ENTER 8").unwrap();
            calc.press_keys(&rcl(MA)).unwrap();
            let before = (
                stack(&calc),
                calc.last_x_value(),
                calc.result_matrix(),
                elements(&calc, MB),
                complex.then(|| imaginary(&calc)),
            );
            calc.press_keys(keys).unwrap();
            assert_eq!(calc.x_value(), A, "{keys}");
            assert!(!calc.matrix(MA).is_lu(), "{keys}");
            assert!(calc.matrix(MA).pivots().is_empty(), "{keys}");
            let after = (
                stack(&calc),
                calc.last_x_value(),
                calc.result_matrix(),
                elements(&calc, MB),
                complex.then(|| imaginary(&calc)),
            );
            assert_eq!(after, before, "{keys} (complex: {complex})");
        }
    }
}

/// Py,x and Cy,x with a number in X keep their numeric meaning, in complex mode too, so
/// a descriptor in Y stays Error 1; a descriptor in X is the transform whatever Y holds.
#[test]
fn py_x_and_cy_x_with_numbers_and_descriptors() {
    let mut calc = Calculator::new();
    calc.press_keys("5 ENTER 3").unwrap();
    assert_display(&mut calc, PYX, "60.0000");
    assert_display(&mut calc, "5 ENTER 3", "3");
    assert_display(&mut calc, CYX, "10.0000");
    for complex in [false, true] {
        for keys in [PYX, CYX] {
            let mut calc = with_a(2, 2);
            if complex {
                calc.press_keys("g 4 8").unwrap();
            }
            // A number in X and a descriptor in Y.
            calc.press_keys(&format!("{} 5", rcl(MA))).unwrap();
            assert_fails(&mut calc, keys, 1);
        }
    }
    // A descriptor in X with a descriptor or a number in Y: both transform.
    let mut calc = with_a(2, 4);
    calc.press_keys(&format!("{} {}", rcl(MA), rcl(MA)))
        .unwrap();
    assert_display(&mut calc, PYX, "A     4  2");
    calc.press_keys(&format!("7 {}", rcl(MA))).unwrap();
    assert_display(&mut calc, CYX, "A     2  4");
}

/// ZC to ZP to ZC and ZP to Z̃ to ZP are the identity, and the elements are not rounded.
#[test]
fn complex_transforms_round_trip() {
    let values = ["1.2345678901", "-2", "3", "4E-50", "5", "-6E50", "7", "8"];
    let mut calc = with(&[(MA, 2, 4, &values)]);
    let original = elements(&calc, MA);
    calc.press_keys(&format!("{} {} {}", rcl(MA), PYX, CYX))
        .unwrap();
    assert_eq!(elements(&calc, MA), original);
    // As ZP (4×2), MATRIX 2 then 3.
    calc.press_keys(PYX).unwrap();
    let zp = elements(&calc, MA);
    calc.press_keys(&format!("{MATRIX_2} {MATRIX_3}")).unwrap();
    assert_eq!(elements(&calc, MA), zp);
    assert_eq!(dims(&calc, MA), (4, 2));
}
