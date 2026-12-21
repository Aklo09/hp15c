//! Properties checked on pseudo-random input with fixed seeds, so a failure replays:
//! every state the keyboard and `step` can reach can be saved and loaded (needs the
//! `serde` feature), including states in the middle of a SOLVE or a ∫.
//!
//! The property that a keyboard error changes nothing needs the private stack-lift flag
//! and is a unit test in `src/lib.rs` (`a_keyboard_error_changes_nothing`). The property
//! that the two exact sums agree needs a private test-only type and is a unit test in
//! `src/math/accumulator.rs` (`exact_sums_agree`).

#[cfg(feature = "serde")]
mod common;

#[cfg(feature = "serde")]
mod reload {
    use crate::common::Numbers;
    use hp15c_core::{Calculator, Key, MatrixName, RunState};

    /// A fixed-seed xorshift generator, as in `no_panic_on_any_key_sequence`.
    struct Xorshift(u64);

    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        /// A number below `n`.
        fn below(&mut self, n: usize) -> usize {
            usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
        }
    }

    /// Saves `calc`, loads it again and requires an equal state. Returns the saved text.
    #[track_caller]
    fn round_trip(calc: &Calculator, context: &str) -> String {
        let json = serde_json::to_string(calc).unwrap();
        let back: Calculator = serde_json::from_str(&json)
            .unwrap_or_else(|e| panic!("cannot load a reachable state ({context}): {e}\n{json}"));
        assert_eq!(&back, calc, "{context}");
        json
    }

    /// The keys that build and use matrices (`f`, `CHS`, `√x`, `eˣ`, `10ˣ`, `RCL`, `STO`,
    /// `÷`, `×`, `1/x`, `EEX`, `SIN`), the digits and ENTER.
    fn matrix_keys() -> Vec<Key> {
        let names = [
            "f", "CHS", "sqrt", "ex", "10x", "RCL", "STO", "/", "*", "1/x", "EEX", "SIN", "0", "1",
            "2", "3", "4", "5", "6", "7", "8", "9", "ENTER",
        ];
        names
            .iter()
            .map(|n| Key::ALL.into_iter().find(|k| k.mnemonic() == *n).unwrap())
            .collect()
    }

    /// Random key presses interleaved with `step`, saving and loading after each key and
    /// each `step`. `favoured` is pressed 80% of the time when it is not empty.
    fn walk(rng: &mut Xorshift, calc: &mut Calculator, keys: usize, favoured: &[Key]) {
        for i in 0..keys {
            let key = if !favoured.is_empty() && rng.below(10) < 8 {
                favoured[rng.below(favoured.len())]
            } else {
                Key::ALL[rng.below(39)]
            };
            calc.press(key);
            round_trip(calc, &format!("key {i}: {}", key.mnemonic()));
            if rng.below(4) == 0 {
                calc.step(rng.below(50));
                round_trip(calc, &format!("step after key {i}"));
            }
        }
    }

    /// The deserialization checks reject inconsistent state, and must never reject a
    /// state the calculator reaches by key presses and `step`. This walks uniformly over
    /// the 39 keys, running programs in between.
    #[test]
    fn every_reachable_state_reloads() {
        let mut rng = Xorshift(0x2545_F491_4F6C_DD1D);
        for _ in 0..15 {
            let mut calc = Calculator::new();
            walk(&mut rng, &mut calc, 300, &[]);
        }
    }

    /// Presses each key of `keys` (mnemonics) with a save and load after each.
    fn press_and_reload(calc: &mut Calculator, keys: &str) {
        for name in keys.split_whitespace() {
            let key = Key::ALL.into_iter().find(|k| k.mnemonic() == name).unwrap();
            calc.press(key);
            round_trip(calc, &format!("key {name} of `{keys}`"));
        }
    }

    /// A uniform walk rarely builds a matrix, so on its own it does not exercise the
    /// LU-flag and pivot-record checks. This walk starts with matrices dimensioned and
    /// filled (A is 2 × 2, B is 2 × 1), favours the matrix keys, and now and then runs a
    /// whole matrix operation (B ÷ A, 1/A, the determinant, a transpose) that leaves
    /// a matrix in LU form. It requires that some state had one.
    #[test]
    fn every_reachable_matrix_state_reloads() {
        let seed = "2 ENTER 2 f SIN sqrt f CHS 1 f RCL 2 STO sqrt 1 STO sqrt 1 STO sqrt \
                    3 STO sqrt f RCL 2 ENTER 1 f SIN ex f CHS 1 f RCL 1 STO ex 2 STO ex f RCL";
        let operations = [
            "RCL f CHS ex RCL f CHS sqrt /",
            "RCL f CHS sqrt 1/x",
            "RCL f CHS sqrt f CHS 9",
            "RCL f CHS sqrt f CHS 4",
            "RCL f CHS ex RCL f CHS sqrt *",
        ];
        let mut rng = Xorshift(0x0DDB_1A5E_5BAD_5EED);
        let favoured = matrix_keys();
        let mut lu = 0;
        for _ in 0..10 {
            let mut calc = Calculator::new();
            for _ in 0..6 {
                calc.press_keys(seed).unwrap();
                round_trip(&calc, "seeded matrices");
                for _ in 0..50 {
                    if rng.below(12) == 0 {
                        press_and_reload(&mut calc, operations[rng.below(operations.len())]);
                    } else {
                        walk(&mut rng, &mut calc, 1, &favoured);
                    }
                    lu += usize::from(MatrixName::ALL.iter().any(|&m| calc.matrix(m).is_lu()));
                }
            }
        }
        assert!(lu > 100, "only {lu} states had a matrix in LU form");
    }

    /// Keys in `lines` as a program (each entry is one program line) and returns to run
    /// mode with the program counter at line 000.
    fn key_in(calc: &mut Calculator, lines: &[&str]) {
        calc.press_keys("g R/S f RDN").unwrap();
        for line in lines {
            calc.press_keys(line).unwrap();
        }
        calc.press_keys("g R/S").unwrap();
    }

    /// Programs that start a SOLVE or a ∫ at label A. They read the search interval or
    /// integration limits from R3 and R4 and a constant from R5, and the function body is
    /// one of a few, one of which fails for x = 0.
    fn program(kind: usize, body: &[&str]) -> Vec<String> {
        let rtn = "g GSB";
        let f = |label: &str| -> Vec<String> {
            let mut lines = vec![format!("f SST {label}")];
            lines.extend(body.iter().map(|s| s.to_string()));
            lines.push(rtn.to_string());
            lines
        };
        let mut lines: Vec<String> = vec!["f SST sqrt".into()];
        let limits = ["RCL 3", "ENTER", "RCL 4"];
        lines.extend(limits.iter().map(|s| s.to_string()));
        match kind {
            // SOLVE.
            0 => {
                lines.extend(["f / 0".into(), rtn.into()]);
                lines.extend(f("0"));
            }
            // ∫.
            1 => {
                lines.extend(["f * 0".into(), rtn.into()]);
                lines.extend(f("0"));
            }
            // ∫ inside the function of a SOLVE: root of ∫ from 0 to 1 of t² − x.
            2 => {
                lines.extend(["f / 0".into(), rtn.into()]);
                lines.extend(
                    [
                        "f SST 0", "STO 2", "0", "ENTER", "1", "f * 1", "RCL 2", "-", rtn,
                    ]
                    .map(String::from),
                );
                lines.extend(["f SST 1", "g sqrt", rtn].map(String::from));
            }
            // SOLVE inside the function of a ∫: ∫ of the root of t² − x over x.
            _ => {
                lines.extend(["f * 0".into(), rtn.into()]);
                lines.extend(
                    [
                        "f SST 0", "STO 2", "0", "ENTER", "8", "f / 1", rtn, "f SST 1", "g sqrt",
                        "RCL 2", "-", rtn,
                    ]
                    .map(String::from),
                );
            }
        }
        lines
    }

    /// A ∫ in progress holds 13-digit decimal sums. They are saved as text such as
    /// `-123E-5`, so they reload exactly: ∫ of cos(sin x) over 0 to π in SCI 9, saved to a
    /// JSON string and loaded again every 3 program lines. The result is the HP-15C
    /// ROM's (found in a simulator, 2026-12-14).
    #[test]
    fn a_saved_integral_reloads_exactly_with_the_default_json_parser() {
        let mut calc = Calculator::new();
        calc.press_keys("g R/S f SST 0 SIN COS g GSB g R/S g 8 f 8 9 0 ENTER g EEX f * 0")
            .unwrap();
        let mut reloads = 0;
        while calc.run_state() != RunState::Stopped {
            calc.step(3);
            round_trip(&calc, &format!("reload {reloads}"));
            reloads += 1;
        }
        assert!(reloads > 100, "only {reloads} reloads");
        assert_eq!(calc.x().to_string(), "2.403939431E0");
        assert_eq!(calc.y().to_string(), "6.570796328E-10");
    }

    /// Reaching SOLVE and ∫ after the issue was filed adds state to the calculator: the
    /// solver or integrator in progress, with its markers on the return stack. This
    /// starts SOLVE, ∫, a ∫ inside a SOLVE and a SOLVE inside a ∫ from random limits,
    /// single-steps them (sometimes halting with a key and resuming with R/S or SST),
    /// and saves and loads after every action. It requires that states with a solver, an
    /// integrator and both in progress were reached.
    #[test]
    fn states_in_the_middle_of_solve_and_integrate_reload() {
        let bodies: [&[&str]; 3] = [&["g sqrt", "RCL 5", "-"], &["SIN"], &["1/x"]];
        let mut rng = Xorshift(0xA076_1D64_78BD_642F);
        let (mut solving, mut integrating) = (0, 0);
        // States with both a solver and an integrator, for ∫ in SOLVE and SOLVE in ∫.
        let mut both = [0; 4];
        for (kind, both_here) in both.iter_mut().enumerate() {
            // Only SOLVE and ∫ alone have a function body to vary; the nested programs
            // have fixed functions, so they get the repetitions instead.
            let (used, repeats) = if kind < 2 { (3, 3) } else { (1, 9) };
            for body in &bodies[..used] {
                for _ in 0..repeats {
                    let mut calc = Calculator::new();
                    let lines = program(kind, body);
                    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                    key_in(&mut calc, &lines);
                    let mut number = |calc: &mut Calculator, reg: u32| {
                        let digits: String = (0..1 + rng.below(3))
                            .map(|_| ["1", "2", "3", "4", "5", "6", "7", "8", "9"][rng.below(9)])
                            .collect::<Vec<_>>()
                            .join(" ");
                        let sign = if rng.below(3) == 0 { " CHS" } else { "" };
                        calc.press_keys(&format!("{digits}{sign} STO {reg}"))
                            .unwrap();
                    };
                    number(&mut calc, 3);
                    number(&mut calc, 4);
                    number(&mut calc, 5);
                    calc.press_keys("f sqrt").unwrap();
                    for action in 0..400 {
                        match rng.below(20) {
                            0 => calc.press(Key::ALL[rng.below(39)]),
                            1 => calc.press_keys("R/S").unwrap(),
                            2 => calc.press_keys("SST").unwrap(),
                            _ => {
                                calc.step(1 + rng.below(3));
                            }
                        }
                        let json = round_trip(&calc, &format!("kind {kind}, action {action}"));
                        let solver = !json.contains("\"solver\":null");
                        let integrator = !json.contains("\"integrator\":null");
                        solving += usize::from(solver);
                        integrating += usize::from(integrator);
                        *both_here += usize::from(solver && integrator);
                        if calc.run_state() == RunState::Stopped && rng.below(4) == 0 {
                            calc.press_keys("f sqrt").unwrap();
                        }
                    }
                }
            }
        }
        assert!(solving > 100, "only {solving} states had a solver");
        assert!(
            integrating > 100,
            "only {integrating} states had an integrator"
        );
        assert!(
            both[2] > 100,
            "only {} states had both in ∫ in SOLVE",
            both[2]
        );
        assert!(
            both[3] > 100,
            "only {} states had both in SOLVE in ∫",
            both[3]
        );
    }
}
