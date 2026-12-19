//! Saving programs as text and loading them back.

mod common;

use common::{assert_display, key_in_program, run_to_stop};
use hp15c_core::{
    ArithOp, Calculator, Digit, DimArg, DyadicFn, FlagArg, FormatArg, FormatKind, Key, Label,
    MatrixFn, MatrixName, MonadicFn, Op, ProgramTextError, ProgramTextErrorKind as Kind, Reg,
    RegArg, RunState, StatFn, Target, Test,
};

fn r(n: u8) -> RegArg {
    RegArg::Direct(Reg::numbered(Digit::new(n).unwrap()))
}

fn rd(n: u8) -> RegArg {
    RegArg::Direct(Reg::dotted(Digit::new(n).unwrap()))
}

fn ri() -> RegArg {
    RegArg::Direct(Reg::I)
}

fn flag(n: u8) -> FlagArg {
    FlagArg::Number(Digit::new(n).unwrap())
}

/// Every programmable op that key sequences of up to 4 keys record in P/R mode.
fn all_ops() -> Vec<Op> {
    fn walk(calc: &Calculator, depth: usize, ops: &mut Vec<Op>) {
        for key in Key::ALL {
            let mut next = calc.clone();
            next.press(key);
            // USER mode changes how STO and RCL are read, and the parser starts without it.
            if !next.is_program_mode() || next.display().annunciators.user {
                continue;
            }
            if next.program_lines().len() > calc.program_lines().len() {
                let op = *next.program_lines().last().unwrap();
                if op.listing().is_some() && !ops.contains(&op) {
                    ops.push(op);
                }
            } else if depth < 4 && next != *calc {
                walk(&next, depth + 1, ops);
            }
        }
    }
    let mut calc = Calculator::new();
    calc.press_keys("g R/S").unwrap();
    let mut ops = Vec::new();
    walk(&calc, 1, &mut ops);
    ops
}

/// The mnemonic that `save_program` writes after the keycodes of `op`.
fn mnemonic(op: Op) -> String {
    let mut calc = Calculator::new();
    calc.load_program(&format!("{}\n", op.listing().unwrap()))
        .unwrap();
    let text = calc.save_program();
    let line = text.lines().nth(1).unwrap();
    line.split_once("  # ").unwrap().1.to_string()
}

/// The text of `ops` the way the listings print them, without line numbers.
fn bare_text(ops: &[Op]) -> String {
    ops.iter()
        .map(|op| format!("{}\n", op.listing().unwrap()))
        .collect()
}

/// Loads `ops` in chunks small enough to fit, checking that they come back unchanged and
/// that saving then loading into a fresh calculator gives the same lines.
#[test]
fn every_programmable_op_round_trips() {
    let ops = all_ops();
    assert!(ops.len() > 500, "{} ops", ops.len());
    for chunk in ops.chunks(100) {
        let mut calc = Calculator::new();
        calc.load_program(&bare_text(chunk)).unwrap();
        assert_eq!(calc.program_lines(), chunk);

        let text = calc.save_program();
        let mut fresh = Calculator::new();
        fresh.load_program(&text).unwrap();
        assert_eq!(fresh.program_lines(), chunk);
        assert_eq!(fresh.save_program(), text);
        for (line, op) in text.lines().skip(1).zip(chunk) {
            assert!(line.contains("  # "), "no mnemonic in {line:?}");
            assert!(!line.ends_with("# "), "empty mnemonic in {line:?}");
            assert_eq!(*op, chunk[line[..3].parse::<usize>().unwrap() - 1]);
        }
    }
}

/// Every matrix instruction, with its listing, mnemonic and size in bytes.
fn matrix_instructions() -> Vec<(Op, String, String, u8)> {
    let mut all = Vec::new();
    for (name, letter, code) in [
        (MatrixName::A, "A", "11"),
        (MatrixName::B, "B", "12"),
        (MatrixName::C, "C", "13"),
        (MatrixName::D, "D", "14"),
        (MatrixName::E, "E", "15"),
    ] {
        let mut add = |op, listing: String, mnemonic: String, bytes| {
            all.push((op, listing, mnemonic, bytes));
        };
        add(
            Op::Dim(DimArg::Matrix(name)),
            format!("42,23,{code}"),
            format!("DIM {letter}"),
            1,
        );
        add(
            Op::RclDim(DimArg::Matrix(name)),
            format!("45,23,{code}"),
            format!("RCL DIM {letter}"),
            1,
        );
        add(
            Op::RclMatrix(name),
            format!("45,16,{code}"),
            format!("RCL MATRIX {letter}"),
            1,
        );
        add(
            Op::StoMatrix(name),
            format!("44,16,{code}"),
            format!("STO MATRIX {letter}"),
            2,
        );
        add(
            Op::SetResult(name),
            format!("42,26,{code}"),
            format!("RESULT {letter}"),
            1,
        );
    }
    all.push((Op::StoResult, "44 26".into(), "STO RESULT".into(), 1));
    all.push((Op::RclResult, "45 26".into(), "RCL RESULT".into(), 1));
    for n in 0..=9 {
        let f = MatrixFn::from_digit(Digit::new(n).unwrap());
        all.push((
            Op::Matrix(f),
            format!("42,16, {n}"),
            format!("MATRIX {n}"),
            2,
        ));
    }
    all
}

/// The matrix instructions are among the ops that round-trip, and each one lists, reads
/// back, is named and takes the number of bytes of Appendix C (p. 218).
#[test]
fn matrix_instructions_round_trip() {
    let ops = all_ops();
    let table = matrix_instructions();
    for (op, listing, name, bytes) in &table {
        assert!(ops.contains(op), "{op:?} cannot be keyed in");
        assert_eq!(op.listing().unwrap().to_string(), *listing, "{op:?}");
        assert_eq!(mnemonic(*op), *name);
        assert_eq!(op.bytes(), *bytes, "{op:?}");
    }
    let lines: Vec<Op> = table.iter().map(|t| t.0).collect();
    let mut calc = Calculator::new();
    calc.load_program(&bare_text(&lines)).unwrap();
    assert_eq!(calc.program_lines(), lines);
    let text = calc.save_program();
    assert!(text.contains("001-42,23,11  # DIM A\n"), "{text}");
    assert!(text.contains("-   44 26  # STO RESULT\n"), "{text}");
    let mut fresh = Calculator::new();
    fresh.load_program(&text).unwrap();
    assert_eq!(fresh.program_lines(), lines);
    // A listing that reads as another instruction is rejected: there is no MATRIX 10 and
    // no matrix letter above E.
    for bad in ["42,16,10", "42,23,16", "44,16,16", "42,26,10"] {
        assert!(Calculator::new().load_program(bad).is_err(), "{bad}");
    }
}

#[test]
fn saved_text_format() {
    let mut calc = Calculator::new();
    assert_eq!(calc.save_program(), "# HP-15C program: 0 lines, 0 bytes\n");
    key_in_program(
        &mut calc,
        &[
            ("f SST . 1", "42,21,.1"),
            ("f 7 2", "42, 7, 2"),
            ("1", "1"),
            (".", "48"),
            ("STO + 1", "44,40, 1"),
        ],
    );
    let expected = "\
# HP-15C program: 5 lines, 8 bytes
001-42,21,.1  # LBL .1
002-42, 7, 2  # FIX 2
003-       1  # 1
004-      48  # .
005-44,40, 1  # STO + 1
";
    assert_eq!(calc.save_program(), expected);
}

/// Program files keep the ASCII `-` in their comments, though `Op`'s `Display` writes `−`.
#[test]
fn saved_comments_keep_the_ascii_minus() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("-", "30"),
            ("STO - 1", "44,30, 1"),
            ("RCL - . 2", "45,30,.2"),
            ("g S+", "43 49"),
            ("STO / 3", "44,10, 3"),
            ("f SST sqrt", "42,21,11"),
            ("f x<>y", "42 34"),
        ],
    );
    let expected = "\
# HP-15C program: 7 lines, 10 bytes
001-      30  # -
002-44,30, 1  # STO - 1
003-45,30,.2  # RCL - .2
004-   43 49  # Σ-
005-44,10, 3  # STO ÷ 3
006-42,21,11  # LBL A
007-   42 34  # CLEAR REG
";
    assert_eq!(calc.save_program(), expected);
}

#[test]
fn mnemonics_use_key_labels() {
    let ops = [
        Op::Label(Label::A),
        Op::Gsb(Target::Label(Label::dotted(Digit::D1))),
        Op::Gto(Target::Indirect),
        Op::StoArith(ArithOp::Add, r(1)),
        Op::Rcl(RegArg::Indirect),
        Op::Exchange(rd(3)),
        Op::Isg(r(2)),
        Op::Dse(ri()),
        Op::SetFlag(flag(0)),
        Op::TestFlag(FlagArg::Indirect),
        Op::Format(FormatKind::Fix, FormatArg::Number(Digit::D2)),
        Op::Format(FormatKind::Sci, FormatArg::Indirect),
        Op::Monadic(MonadicFn::Sqrt),
        Op::Monadic(MonadicFn::Square),
        Op::Dyadic(DyadicFn::Power),
        Op::Monadic(MonadicFn::Reciprocal),
        Op::SwapXY,
        Op::RollDown,
        Op::RollUp,
        Op::Test(Test::XLeY),
        Op::Test(Test::XEqZero),
        Op::Test(Test::XEqY),
        Op::Enter,
        Op::Chs,
        Op::Eex,
        Op::DecimalPoint,
        Op::Digit(Digit::D7),
        Op::Rtn,
        Op::RunStop,
        Op::Pause,
        Op::Dim(DimArg::Registers),
        Op::RclDim(DimArg::Registers),
        Op::ClearReg,
        Op::Stat(StatFn::Clear),
        Op::Stat(StatFn::Recall),
        Op::Dim(DimArg::Matrix(MatrixName::A)),
        Op::RclMatrix(MatrixName::B),
        Op::Matrix(MatrixFn::ResetIndices),
    ];
    let names = [
        "LBL A",
        "GSB .1",
        "GTO I",
        "STO + 1",
        "RCL (i)",
        "x⇄ .3",
        "ISG 2",
        "DSE I",
        "SF 0",
        "F? I",
        "FIX 2",
        "SCI I",
        "√x",
        "x²",
        "yˣ",
        "1/x",
        "x⇄y",
        "R↓",
        "R↑",
        "x≤y",
        "x=0",
        "TEST 5",
        "ENTER",
        "CHS",
        "EEX",
        ".",
        "7",
        "RTN",
        "R/S",
        "PSE",
        "DIM (i)",
        "RCL DIM (i)",
        "CLEAR REG",
        "CLEAR Σ",
        "RCL Σ+",
        "DIM A",
        "RCL MATRIX B",
        "MATRIX 1",
    ];
    assert_eq!(ops.len(), names.len());
    for (op, name) in ops.iter().zip(names) {
        assert_eq!(mnemonic(*op), name);
    }
}

/// The sound level program of the Handbook (p. 81), saved and run from the loaded copy.
#[test]
fn handbook_program_saved_and_reloaded() {
    let mut calc = Calculator::new();
    key_in_program(
        &mut calc,
        &[
            ("f SST 10x", "42,21,13"),
            ("3", "3"),
            (".", "48"),
            ("2", "2"),
            ("/", "10"),
            ("g 10x", "43 13"),
            ("2", "2"),
            ("0", "0"),
            ("*", "20"),
            ("CHS", "16"),
            ("1", "1"),
            ("3", "3"),
            ("8", "8"),
            ("+", "40"),
            ("g GSB", "43 32"),
        ],
    );
    let text = calc.save_program();
    assert!(text.starts_with("# HP-15C program: 15 lines, 15 bytes\n"));
    let mut fresh = Calculator::new();
    fresh.load_program(&text).unwrap();
    assert_eq!(fresh.program_lines(), calc.program_lines());
    fresh.press_keys("3 0 0 0 f 10x").unwrap();
    run_to_stop(&mut fresh);
    assert_eq!(fresh.display().text, "78.5606");
}

#[test]
fn hand_written_text_without_line_numbers() {
    let mut calc = Calculator::new();
    // LBL A, x², RTN, with comments, blank lines and mixed separators.
    let text = "\
# squares X

42,21,11   # LBL A
  43 11
43,32 # RTN   # extra # signs
";
    calc.load_program(text).unwrap();
    assert_eq!(calc.program_lines().len(), 3);
    calc.press_keys("7 f sqrt").unwrap();
    run_to_stop(&mut calc);
    assert_eq!(calc.display().text, "49.0000");
}

#[test]
fn line_numbers_are_optional_and_checked() {
    let mut calc = Calculator::new();
    calc.load_program("000-\n001 42 21 11\n002-   43 11\n003 43 32\n")
        .unwrap();
    assert_eq!(calc.program_lines().len(), 3);
    // A mix of numbered and unnumbered lines. `43 32` is not a number: it has two digits.
    calc.load_program("42,21,11\n002-43 11\n43 32\n").unwrap();
    assert_eq!(calc.program_lines().len(), 3);
    // The line numbers 1 to 3 digits long before a dash are numbers too.
    assert_eq!(
        calc.load_program("1-1\n2-2\n")
            .map(|()| calc.program_lines().len()),
        Ok(2)
    );
    // A wrong number is an error.
    assert!(calc.load_program("001 42 21 11\n004-43 32\n").is_err());
}

#[test]
fn abbreviated_sequences_decode_like_typing() {
    let mut calc = Calculator::new();
    // 44 25 is STO f TAN, which is STO I; 45 24 is RCL (i).
    calc.load_program("44 25\n45 24\n44 40 25\n").unwrap();
    assert_eq!(
        calc.program_lines(),
        [
            Op::Sto(ri()),
            Op::Rcl(RegArg::Indirect),
            Op::StoArith(ArithOp::Add, ri())
        ]
    );
    // It is listed the way the calculator lists it.
    assert!(calc.save_program().contains("001-   44 25  # STO I"));
}

#[test]
fn abbreviated_program_runs() {
    let mut calc = Calculator::new();
    calc.load_program("42 21 1\n44 25\n45 25\n43 32\n").unwrap();
    // Store 5 in I through the program, then recall it.
    calc.press_keys("5 GTO 1 R/S").unwrap();
    // GTO moves only; R/S runs.
    run_to_stop(&mut calc);
    assert_eq!(calc.index_register().to_f64(), 5.0);
}

fn load_err(text: &str) -> ProgramTextError {
    let mut calc = Calculator::new();
    calc.load_program(text).unwrap_err()
}

#[test]
fn each_error_kind_names_its_line() {
    let e = load_err("42 21 11\n\n99\n");
    assert_eq!(
        (e.line, e.kind.clone()),
        (3, Kind::UnknownKeycode("99".into()))
    );
    assert_eq!(e.to_string(), "line 3: unknown keycode 99");
    assert!(matches!(load_err("1\n.x\n").kind, Kind::UnknownKeycode(_)));
    assert!(matches!(
        load_err("1\n123\n").kind,
        Kind::WrongLineNumber { .. }
    ));
    assert!(matches!(
        load_err("1\n100,2\n").kind,
        Kind::UnknownKeycode(_)
    ));

    // Nothing, half an instruction, and two instructions.
    assert_eq!(load_err("1\n002-\n").kind, Kind::NotOneInstruction);
    assert_eq!(load_err("1\n42\n").line, 2);
    assert_eq!(load_err("42 21\n").kind, Kind::NotOneInstruction);
    assert_eq!(load_err("1\n1 2\n").kind, Kind::NotOneInstruction);
    assert_eq!(load_err("1 2 3 4 5 6\n").kind, Kind::NotOneInstruction);
    assert_eq!(load_err("41\n").kind, Kind::NotOneInstruction);

    // Backspace, SST and P/R are not programmable.
    for text in ["35", "21", "43 21"] {
        assert_eq!(
            load_err(&format!("1\n{text}\n")).kind,
            Kind::NotProgrammable
        );
    }

    // Keycodes that do not form one instruction are rejected, even when the key that
    // cancels the first one would be recorded as itself on the keyboard: 44 23 is STO
    // then SIN, not SIN.
    for text in ["44 23", "45 11 23", "42 21 23", "43 12 23"] {
        let e = load_err(&format!(
            "1
{text}
"
        ));
        assert_eq!(e.line, 2, "{text}");
        assert!(
            matches!(
                e.kind,
                Kind::NotOneInstruction | Kind::ListingMismatch { .. }
            ),
            "{text}: {:?}",
            e.kind
        );
    }
    assert_eq!(
        load_err(
            "1
44 23
"
        )
        .kind,
        Kind::NotOneInstruction
    );

    // 42 11 would be GSB A, which is listed 32 11.
    let e = load_err("1\n2\n42 11\n");
    assert_eq!(e.line, 3);
    assert_eq!(
        e.kind,
        Kind::ListingMismatch {
            listed: "32 11".into()
        }
    );
    assert!(matches!(
        load_err("44 48 3\n").kind,
        Kind::ListingMismatch { .. }
    ));

    // A repeated and a missing line.
    let e = load_err("001-1\n001-2\n");
    assert_eq!(e.line, 2);
    assert_eq!(
        e.kind,
        Kind::WrongLineNumber {
            expected: 2,
            found: 1
        }
    );
    let e = load_err("# header\n001-1\n003-2\n");
    assert_eq!(e.line, 3);
    assert_eq!(
        e.kind,
        Kind::WrongLineNumber {
            expected: 2,
            found: 3
        }
    );
    assert!(matches!(
        load_err("99999999999999999999999-1\n").kind,
        Kind::WrongLineNumber {
            found: u64::MAX,
            ..
        }
    ));
    // 000 is skipped only before the first line.
    assert!(matches!(
        load_err("1\n000-\n").kind,
        Kind::WrongLineNumber { .. }
    ));
    assert!(matches!(
        load_err("000-1\n").kind,
        Kind::WrongLineNumber { .. }
    ));
}

#[test]
fn failed_load_changes_nothing() {
    let mut calc = Calculator::new();
    key_in_program(&mut calc, &[("1", "1"), ("2", "2"), ("3", "3")]);
    calc.press_keys("g R/S").unwrap();
    calc.press_keys("GTO CHS 0 0 2").unwrap();
    calc.press_keys("g R/S").unwrap();
    let before = calc.clone();
    let lines = calc.program_lines().to_vec();
    assert!(calc.load_program("1\n2\n99\n").is_err());
    assert_eq!(calc.program_lines(), lines);
    assert_eq!(calc.current_line(), 2);
    assert_eq!(calc.save_program(), before.save_program());
    assert_eq!(calc.display(), before.display());
}

#[test]
fn successful_load_keeps_the_rest_of_the_state() {
    let mut calc = Calculator::new();
    calc.press_keys("7 STO 3 5 ENTER 6 g 4 2 f RCL").unwrap();
    assert!(calc.display().annunciators.user);
    calc.press_keys("g R/S").unwrap();
    let (x, y) = (calc.x(), calc.y());
    calc.load_program("42 21 11\n43 32\n").unwrap();
    assert_eq!(calc.program_lines().len(), 2);
    assert_eq!(calc.current_line(), 0);
    assert!(calc.is_program_mode());
    assert!(calc.display().annunciators.user);
    assert_eq!((calc.x(), calc.y()), (x, y));
    assert_eq!(
        calc.register(Reg::numbered(Digit::D3)).unwrap().to_f64(),
        7.0
    );
}

#[test]
fn load_in_program_mode_and_stops_a_running_program() {
    let mut calc = Calculator::new();
    calc.load_program("42 21 11\n1\n22 11\n").unwrap();
    // A program that loops forever, started and then replaced.
    calc.press_keys("f sqrt").unwrap();
    assert_eq!(calc.step(10), RunState::Running);
    calc.load_program("1\n").unwrap();
    assert_eq!(calc.run_state(), RunState::Stopped);
    assert_eq!(calc.current_line(), 0);
    assert_eq!(calc.program_lines(), [Op::Digit(Digit::D1)]);

    // P/R mode stays on.
    let mut calc = Calculator::new();
    assert_display(&mut calc, "g R/S", "000-");
    calc.load_program("1\n2\n").unwrap();
    assert!(calc.is_program_mode());
    assert_eq!(calc.display().text, "000-");
}

#[test]
fn fit_check_depends_on_dd() {
    // 300 one-byte lines take 43 registers. With dd = 19 there are 46 free; with
    // dd = 30 only 35 are, which hold 245 bytes.
    let text = "1\n".repeat(300);
    let mut calc = Calculator::new();
    calc.load_program(&text).unwrap();
    assert_eq!(calc.program_lines().len(), 300);

    let mut small = Calculator::new();
    small.press_keys("3 0 f SIN COS").unwrap();
    let e = small.load_program(&text).unwrap_err();
    assert_eq!(e.line, 246);
    assert_eq!(
        e.kind,
        Kind::DoesNotFit {
            bytes: 246,
            available: 245
        }
    );
    assert_eq!(small.program_lines().len(), 0);
    small.load_program(&"1\n".repeat(245)).unwrap();
    assert_eq!(small.program_lines().len(), 245);

    // Shrinking the data registers makes room again.
    small.press_keys("1 f SIN COS").unwrap();
    small.load_program(&text).unwrap();
    assert_eq!(small.program_lines().len(), 300);
}

#[test]
fn garbage_never_panics() {
    let long = "9".repeat(100_000);
    let many = "1,".repeat(100_000);
    let inputs = [
        "".to_string(),
        "\0\0\0".into(),
        "é\n日本語\n42 21 11 ☃\n".into(),
        "-\n--\n,,,\n..\n.\n.é\n#\n###\n".into(),
        "999999999999999999999999999999999999-1".into(),
        "255\n256\n-1\n+1\n1e5\n0x10\n".into(),
        "100 101 102\n".into(),
        long.clone(),
        format!("{long}-{long}"),
        format!("1 {long}"),
        many,
        "\r\n\r\n1\r\n".into(),
        "42 21 11 # é".into(),
        "é-1".into(),
        "001é 1".into(),
    ];
    for text in &inputs {
        let mut calc = Calculator::new();
        let _ = calc.load_program(text);
    }
    // Every two-field line of keycodes 0 to 99 either loads or fails cleanly.
    for a in 0..100 {
        for b in 0..100 {
            let mut calc = Calculator::new();
            if calc.load_program(&format!("{a} {b}")).is_ok() {
                let saved = calc.save_program();
                let mut again = Calculator::new();
                again.load_program(&saved).unwrap();
                assert_eq!(again.program_lines(), calc.program_lines());
            }
        }
    }
}

#[test]
fn failed_load_keeps_a_running_program_and_its_returns() {
    let mut calc = Calculator::new();
    // LBL A, GSB B, GTO A, LBL B, PSE, RTN: nests one return, then pauses.
    calc.load_program("42,21,11\n32 12\n22 11\n42,21,12\n42 31\n43 32\n")
        .unwrap();
    calc.press_keys("f sqrt").unwrap();
    assert_eq!(calc.step(10), RunState::Paused);
    let before = calc.clone();
    let line = calc.current_line();
    assert!(calc.load_program("1\n99\n").is_err());
    assert_eq!(calc.run_state(), RunState::Paused);
    assert_eq!(calc.current_line(), line);
    assert_eq!(calc.program_lines(), before.program_lines());
    // The pause ends and the program returns through the pending GSB as before.
    let mut a = calc.clone();
    let mut b = before;
    for _ in 0..5 {
        assert_eq!(a.step(3), b.step(3));
        assert_eq!(a.current_line(), b.current_line());
    }
}
