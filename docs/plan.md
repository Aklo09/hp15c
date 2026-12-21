# HP-15C emulator: plan and status

## Where things stand (2026-12-13)

| Milestone | Status |
|---|---|
| 1. Foundation | Merged into `main` (PR #1) |
| 2. Scientific functions | Merged into `main` (PR #1) |
| 3. Programming | Merged into `main` (PR #2) |
| 4. Complex numbers | Merged into `main` (PR #3) |
| 5. Matrices | Merged into `main` (PR #4) |
| 6. SOLVE and ∫ | Merged into `main` (PR #18) |
| 7. Finishing the core library | Steps 1–3 and the hardware checklist merged into `main` (PR #19); step 6 (issues #20–#22) done. Both checklist rounds run and their differences fixed (steps 7 and 8); issue #7 done (step 4); issues #25 and #26 done (step 9). Milestone complete. A third checklist round is run and its differences fixed (step 10) |
| 8. A prototype front end | Steps 1 (the desktop app), 2 (the same app in a browser), 3 (layout for small screens) and 4 (publishing) done |
| 9. SOLVE follows HP's search | Done, and confirmed on a real HP-15C (checks round 5) |

Milestone 7 steps, one at a time because each touches many files:
1. **Digit separators** (Owner's Handbook p. 61): ON/. swaps the radix mark and the digit-group separator, so 12345.67 shows as `12,345.67` or `12.345,67`. The emulator does not model switching off, so a front end maps the key chord to a `Calculator` method. Done: `Calculator::swap_digit_separators` and `RadixMark`.
2. **Issue #9:** a `Digit` type for the 0–9 values in `Op`, `Notation` and `FlagArg`, so that a saved state with an impossible display format is rejected on load. Done.
3. **Issue #8:** narrow the public API to what a front end needs. Done: the crate-root re-exports and `math` are the public API; `Op` and `ProgramTextErrorKind` are `#[non_exhaustive]`. `Calculator::format` (issue #29) formats any value as the display formats X.
4. **Issue #7:** debug assertions beside the silent fallbacks on conversions that cannot fail. Done: `.or_invariant(fallback)` (`invariant.rs`) asserts in debug builds and returns the fallback in release.
5. **Hardware checklist:** one check per open question in `docs/open-issues.md` and per *unverified* choice in `docs/decisions.md`, each with exact keystrokes from a cleared calculator. `docs/measurements.md` holds each check with the emulator's reading before it, the user's reading and the outcome.
6. **Issues #20–#22,** from the review of 2026-12-09. Done:
   - #20: the status in the README and in this file, and the "Format stability" entry in `docs/decisions.md`.
   - #21: a ∫ in progress saves its running sums as bit patterns, so it reloads exactly with any JSON parser, and the tests no longer need serde_json's `float_roundtrip` feature.
   - #22: the Romberg row is a fixed four-column array with no unchecked indexing, the SOLVE search no longer copies its sample list for every function value, and CI builds the documentation.
7. **First checklist round** (2026-12-09, results in `docs/measurements.md`). 22 of the 34 checks matched, and their *unverified* notes are gone. Fixed:
   - the digit separators also swap in program lines;
   - a number with an exponent fills the 10 digit cells, mantissa at the left and exponent at the right (`1.0000   15`, `1.000000-04`), and MEM right-aligns the program registers (`19 46  0-0`);
   - EEX is ignored after more than seven integer digits or with a mantissa below 0.000001;
   - GTO from the keyboard clears pending returns.

   The other differences went to a second round of checks, which pinned down their rules.
8. **Second checklist round** (2026-12-09). It confirmed RCL Σ+ in Complex mode, `f I` leaving LASTx, entry after an ignored EEX, GTO CHS clearing returns and SOLVE calling Y first. Fixed:
   - program lines fill the display's cells: `002- 43 32`, `001-42,21, .2`; MEM fields are right-aligned (` 1 64  0-0`);
   - CLEAR PREFIX ends digit entry;
   - `STO g (i)` and `RCL g (i)` with a number in I use register (i);
   - a zero pivot becomes 10⁻¹⁰ times the power of ten of its column's largest element;
   - an error inside SOLVE's function keeps the SOLVE, so R/S goes on;
   - from two equal estimates SOLVE calls the moved one first;
   - a key that does not fit after a prefix cancels it and then acts as itself.

   The rules inferred rather than measured are listed in `docs/open-issues.md`.
9. **Issues #25 and #26,** for front ends. Done:
   - #25: `Calculator::internal_errors` counts the invariant fallbacks a release build takes, and the `or_invariant` calls that only narrowed a value the types could express are gone;
   - #26: `Calculator::pending` returns the instruction waiting for its argument and the argument keys typed so far.
10. **Third checklist round** (2026-12-12), in `docs/checks-round3.md` (checks 35–64), from the open questions in `docs/open-issues.md` and the *unverified* choices in `docs/decisions.md`. 19 checks matched. Fixed:
    - a number being keyed in shows a point only if `.` was typed (`3`, not `3.`), and EEX turns a zero mantissa into 1;
    - GSB .n is two bytes;
    - CLEAR Σ leaves the imaginary stack alone;
    - `STO g (i)` and `RCL g (i)` with a number in I accept descriptors;
    - storing a matrix element clears the matrix's LU form.

    - after follow-up checks 65, 66 and 68: a `.n` register in a two-field program line (`001-  44 .3`); a key that does not fit after the `f` inside GTO acts as an `f`-shifted key (`GTO f SIN` starts DIM); a 0×0 matrix works as an empty matrix.

    Check 62 matches since the matrix arithmetic follows the firmware's 13-digit working (`docs/decisions.md`).
11. **Issues #29–#31,** for front ends that show more than the real display:
    - #29: `Calculator::format(value)` formats any number or descriptor as the display formats X. Done.
    - #30: `Op` implements `Display` with the instruction's name (`LBL .2`, `STO + 1`), the same names saved program files carry as comments. Done.
    - #31: `Op::keys` and `Op::key_labels` give the keys that key an instruction in and the label each reads in its position (`f LBL . 2`). Done.

    The README's "For front ends" section lists these additions.
12. **Fourth checklist round,** in `docs/checks-round4.md`: checks 69–81 from the questions still open in `docs/open-issues.md`, and follow-ups 82–99, all run on an original HP-15C (2026-12-13). Digit entry, SST through a SOLVE and writes to an LU form are fixed, the last from the original firmware run in a microcode simulator (check 97 included). Checks 73 and 74 still differ, because the SOLVE search is not HP's: Milestone 9.
13. **Issue #34:** `Key::labels` gives the labels printed on and around each key, for front ends that draw the keyboard. Done.
14. **Issue #36:** `Pending` implements `Display` with the instruction waiting for its argument and the keys typed so far (`STO + .`, `GTO CHS 01`), in the same symbols as `Op`'s names. The app's side panel uses it. Done.
15. **Issue #41:** `Calculator::hold` and `release` model held keys: the displays shown only while a key is held, the keys that act on release, and `hold_timeout` for the `null` after about 3 seconds. The app holds a clicked key until the mouse button comes up. Done.

Milestone 8 steps, a prototype front end on eframe/egui, so the emulator can be tried by hand and gaps in the core's API show up:
1. **Desktop app:** the crate `crates/hp15c-app`. It shows the display and the 39-key keyboard, clickable and typed, and a side panel with the stack, LASTx, the registers, the flags, the pending instruction and the program listing. The state persists like Continuous Memory, and a menu offers Reset, the digit-separator swap and program text in and out. The core is not changed; a gap in its API becomes a GitHub issue. Done.
2. **Web build:** the same crate built for `wasm32-unknown-unknown` with trunk. The state is kept in the browser's local storage. CI lints it for the browser. Done (2026-12-19); tried in Chrome on a Mac: typed keys, clicks, touch, a held key, a program with PSE, program text and reloading the page.
3. **Layout for small screens,** a phone held sideways first: the display and keyboard scale to the space, and the side panel opens on demand (on a wide window it can stay open). Touch must not zoom the page or select text. Done (2026-12-19): the sizes are worked out in `layout.rs`; tried on an iPhone 14 Pro.
4. **Publishing** on GitHub Pages from `main`, with a home screen icon: <https://aklo09.github.io/hp15c/>, published by the `publish` job of CI. Done (2026-12-19).

Milestone 6 steps (Owner's Handbook Sections 13 and 14, pp. 180–204, and Appendices C–E; Advanced Functions Handbook Sections 1 and 2, pp. 10–55, and p. 63):
1. **1, SOLVE:** the instruction (`f ÷ label`, keycode `42,10,n`, two bytes); running the user's function through the executor, with the stack filled with x before each call; the root search; the results in X, Y, Z and T; Error 8 from the keyboard and the skip in a program; the single-estimate rule; Error 7 for SOLVE inside SOLVE; Error 10 when 5 pool registers are not free; the pending returns it uses; R/S halting and resuming it; complex mode using the real stack only. Tested with the examples of Section 13 and Appendix D, in `tests/handbook_solve_and_integrate.rs`. Done: the search is in `math/solve.rs`, its driving in `exec.rs`.
2. **2, ∫:** the instruction (`f ×`, keycode `42,20,n`); a Romberg method on the substitution x = 3u/2 − u³/2 (AFH pp. 40–41); the uncertainty from the display format (FIX absolute, SCI and ENG relative, n from I down to −6); X, Y, Z and T after it (integral, uncertainty, upper and lower limit); the current approximation in LASTx; Error 7 for ∫ inside ∫; ∫ inside SOLVE's function and SOLVE inside ∫'s both work (pp. 193 and 203); Error 10 when 23 pool registers are not free, for ∫ alone or with SOLVE. Tested with the examples of Section 14 and Appendix E. Done: the method in `math/integrate.rs` is fitted to 16 runs measured on a real HP-15C (`docs/measurements.md`).
3. **3, end to end:** the applications of AFH Sections 1 and 2, and the three applications left waiting: Solving a System of Nonlinear Equations (AFH Section 4), Contour Integrals and Complex Potentials (AFH Section 3). Also the property tests of issue #10: a keyboard error changes nothing, every reachable state (including SOLVE and ∫ in progress) saves and reloads, and the two exact-sum implementations agree. Done: `tests/handbook_solve_programs.rs`, `tests/handbook_integrate_programs.rs`, the three applications in `handbook_complex_programs.rs` and `handbook_matrix_programs.rs`, and `tests/properties.rs`. It found three defects, fixed in step 4; one test stays ignored, the sunrise search of AFH pp. 15–16 (`docs/open-issues.md`).
4. **4, fixes from step 3:** `RCL Σ+` (Owner's Handbook p. 50); SOLVE and ∫ set the imaginary stack to zero before each call of the function, which the contour integral program (AFH pp. 73–76) needs; ∫'s stopping rule, so that in short display formats it matches the Handbook's printed results (AFH pp. 46, 73–76 and 102–107) while keeping the 16 measured runs. Done: the zeroing was seen in a run on a real HP-15C that halts at each call, and a run without halts is to be repeated (`docs/measurements.md`); the stopping rule now accepts only Romberg columns 2 and 3.

The root search follows the Handbooks' descriptions, not HP's ROM, so roots match the Handbooks to the digits they show, while values that depend on the exact search path (the x left after Error 8, the "previous estimate" in Y, a root found inside a tolerance band) may differ until Milestone 9. Tests assert those through the property the Handbook describes instead. The integration follows the ROM's arithmetic, worked out in a simulator (`docs/decisions.md`), and its tests assert the ROM's digits.

Milestone 5 steps (done; Owner's Handbook Section 12, pp. 138–179, and Appendix C; Advanced Functions Handbook Section 4, pp. 82–99):
1. **1a, descriptors and matrix memory:** a stack or storage register holds a number or a matrix descriptor (A–E); matrices A–E with their dimensions and elements in the shared pool (one register per element, Error 10); DIM A–E, MATRIX 0 and 1, RCL DIM, RCL MATRIX, STO MATRIX (copy or fill), RESULT; the descriptor display; the tests on descriptors; Error 1 for any number operation given a descriptor. Done.
2. **1b, matrix elements:** STO and RCL A–E through R0 and R1, STO g and RCL g through Y and X, USER-mode auto-increment (and the `u` program lines that skip after the last element), register arithmetic, x⇄, ISG and DSE on elements, and descriptors in I: (i), DIM I, RCL DIM I, GTO I and GSB I. Done.
3. **2, matrix operations:** + − × ÷ with matrices and scalars, CHS, 1/x (inverse), MATRIX 4–9 (transpose, YᵀX, residual, row norm, Frobenius norm, determinant), LU form and AX = B, Error 11, and the stack and LASTx rules for matrix results. Done: the operations are in `matrix_ops.rs`, the arithmetic in `math/linalg.rs`.
4. **3, complex matrices:** Py,x and Cy,x on descriptors (ZC to ZP and back) and MATRIX 2 and 3 (ZP to Z̃ and back). Done, in `matrix_ops.rs` and `math/linalg.rs`.
5. **4, end to end:** the Section 12 examples and the Advanced Functions Handbook Section 4 applications that need no SOLVE or ∫, as integration tests. Done: the Section 12 examples in `tests/handbook_matrices.rs`, the Section 4 applications in `tests/handbook_matrix_programs.rs`, and the Section 3 matrix-storage program in `tests/handbook_complex_programs.rs`. Left for Milestone 6: Solving a System of Nonlinear Equations (needs ∫) and Complex Potentials (needs SOLVE).

Milestone 4 steps (done; Owner's Handbook Section 11, pp. 120–137; Advanced Functions Handbook Section 3, pp. 56–64):
1. **1, complex mode and stack:** flag 8 and the imaginary stack (X, Y, Z, T and LASTx, five registers from the pool, Error 10 when they are not free), the C annunciator, `f I` (keycode 42 25), `Re⇄Im` (42 30), `f (i)` to show the imaginary part, the rule that a new number zeroes imaginary X (except after ← and CLx), the stack operations on both stacks, and the real-only operations (CHS, CLx, ←, STO, RCL). Done.
2. **2, complex functions:** + − × ÷ yˣ, √x x² LN LOG eˣ 10ˣ 1/x ABS, the trigonometric and hyperbolic functions and their inverses in radians, →P and →R in the angle mode, complex results from real arguments in complex mode (√−5, asin 2.404), the complex tests x=0, TEST 0, 5 and 6, and the principal branches of the Advanced Functions Handbook (pp. 59–62). Done, in `math/complex.rs`.
3. **3, end to end:** the Section 11 examples and problems, including the two programs, as integration tests. Done, in `tests/handbook_complex.rs` and `tests/handbook_complex_programs.rs`, with the Advanced Functions Handbook applications that need no matrices, SOLVE or ∫ (nth roots, Newton's method for complex roots). The matrix-storage application was added in Milestone 5; the contour-integral and complex-potential applications wait for Milestone 6.

Milestone 3 steps (done):
1. **1a, instruction set:** every programming instruction as an `Op`, its parsing, keycode listing and size in bytes. Done.
2. **Stack lift fix:** `Op::lift_effect()` gives each instruction's effect from Appendix B; STO enables lift, CLEAR REG and CLEAR Σ are neutral. Done.
3. **1b, registers:** R20–R65, DIM (i), (i) indirection, flags, x⇄, ISG/DSE, FIX/SCI/ENG I. Done. The skip results of ISG, DSE and F? are computed by `loop_step` and `flag_is_set` in `storage.rs` and are acted on in step 3.
4. **2, program memory:** P/R mode, line editing, the memory pool and Error 4/10, MEM. Done. `Program` in `program.rs` gives the executor `len`, `line(n)`, `current` and `go_to`.
5. **3, execution:** labels, GTO/GSB/RTN, R/S, PSE, tests, SST in Run mode, USER mode, `step(max_ops)`, the automatic RTN at the end of memory, and acting on the skip results of ISG, DSE and F?. Done; the executor is in `exec.rs`.
6. **4, end to end:** Owner's Handbook programs as integration tests. Done: every program and answered problem in Sections 6–10 (pp. 66–117), in `tests/handbook_programs.rs` and `tests/handbook_registers_and_programming.rs`.
7. **5, program files:** save a program as text and load it back. The real HP-15C cannot do this. Done, in `program_text.rs`; the format is under "Program files" in [decisions.md](decisions.md).
   - **Format:** one line per instruction, as the Owner's Handbook lists programs: line number, keycodes (`001-42,21,11`) and an optional `# LBL A` comment with the mnemonic, which loading ignores.
   - **Loading** feeds each line's keycodes, as keys, to a fresh parser (USER mode on only for a `u` line, from Milestone 5), so the parser stays the only decoder. The `f` that abbreviated sequences leave out, and dotted labels and registers (`.3` is `.` then `3`), decode as when typed. Details are under "Program files" in [decisions.md](decisions.md).
   - **Errors:** a line that cannot be read, or a program that does not fit, fails with the file's line number and leaves the current program unchanged.
   - **Where it lives:** the core converts between a program and text. Reading and writing files belongs to the front ends.
   - **Later, maybe:** reading the text formats of other HP-15C simulators. Check their real format before relying on it.

Ask before committing each step or milestone and before starting the next milestone.

## Goal

An HP-15C emulator written in Rust. The user chose:
- **Approach:** reimplement the calculator's behavior directly. No ROM and no CPU emulation.
- **Interface:** a core library. A prototype front end on eframe/egui (Milestone 8) is a sibling crate; others can be added the same way.
- **Scope:** the full HP-15C feature set, built in milestones.

The reference for behavior is the *HP-15C Owner's Handbook*. Its worked examples are the test suite.

## Layout

The public API is what `lib.rs` re-exports at the crate root, plus the functions in `math`. Every other module is private to the crate.

```
Cargo.toml                    workspace; members = ["crates/hp15c-core", "crates/hp15c-app"]
crates/hp15c-core/src/
  lib.rs        Calculator: the struct, new() and the internal-error count; declares the modules below
  keyboard.rs   Calculator::press(), press_keys(), hold() and release(), with the held-key and overlay types
  view.rs       Calculator::display(), format(), pending(), swap_digit_separators() and the read-only getters
  apply.rs      Calculator::execute() and apply(): the instruction executor and its helpers
  storage.rs    register, matrix-element and flag addressing for STO, RCL, ISG, DSE and the rest
  persist.rs    the serde form of a Calculator and its checks, save_program() and load_program()
  number.rs     Real: 10-digit decimal (u64 mantissa, exponent −99..=99)
  keys.rs       Key (39 keys, HP keycodes), key mnemonics, printed labels (KeyLabels) and positions
  digit.rs      Digit: a value from 0 to 9 (digit keys, FIX/SCI/ENG, flags, registers, labels, MATRIX n)
  op.rs         Op: one decoded instruction, a plain Copy value
  parser.rs     Key presses → Op (f/g prefixes, pending STO/RCL/HYP arguments)
  direct.rs     the one table of instructions one key completes, after an optional f or g, used both ways
  pending.rs    Pending: the waiting instruction as Calculator::pending() reports it
  entry.rs      digit entry (digits, ., EEX, CHS, ←)
  stack.rs      X Y Z T, LASTx (StackRegister) of the real and the imaginary stack, stack lift
  program.rs    program memory: the lines, the current line, editing, label search
  exec.rs       running programs: RunState, step(), the return stack, driving SOLVE and ∫
  program_text.rs  saving and loading programs as text
  op_text.rs    an Op's name (Display), keys(), key_labels() and listing(), all from one table of keys
  matrix.rs     matrices A–E, descriptors and the Value type
  matrix_ops.rs the matrix operations: + − × ÷, 1/x, CHS, MATRIX 2–9, Py,x, Cy,x
  memory.rs     R0–R65 up to the highest allocated register (DIM (i)), and I; statistics registers R2–R7
  flags.rs      flags 0–9 (8 complex, 9 overflow)
  display.rs    FIX/SCI/ENG text, the LCD cells, annunciators, RND rounding, the digit separators
  driver.rs     Driver: program frames, the PSE pause and the 3-second key hold, for front ends
  error.rs      HP errors 0–11, and OutOfRange for a number that does not fit a type
  math/         sci.rs, conv.rs, prob.rs: pure functions of Real (public);
                complex.rs: the complex functions (public);
                linalg.rs (the matrix arithmetic behind matrix_ops.rs), stats.rs, solve.rs (the
                SOLVE search), integrate.rs (the ∫ method): private;
                accumulator.rs: a test-only exact sum
crates/hp15c-app/src/         the prototype front end (eframe/egui; Milestone 8)
  main.rs       the entry point: the desktop window, or web.rs in a browser
  web.rs        starts the app on the page's canvas (browser only)
  app.rs        App: the Calculator and its Driver, which key is held by what, saved state, the window and the panel's buttons
  display.rs    draws the LCD: Lcd::cells, the annunciators, blinking
  layout.rs     the scale of the calculator and the place of the panel, from the window size
  keyboard.rs   draws the 39 keys from Key::ALL, Key::labels and Key::position; the PC key map
  panel.rs      the side panel: stack, registers, pending instruction, program listing
  window_tests.rs  tests that run the whole app without a window, by tapping what it draws
  fonts.rs      DejaVu Sans (assets/) as a fallback for the label symbols
crates/hp15c-app/index.html, Trunk.toml   the page for the browser and its build (output in target/web)
crates/hp15c-app/web/         the icon and the manifest for a phone's home screen
crates/hp15c-core/tests/
  common/mod.rs        helpers shared by the tests: assert_display / assert_stack, Numbers (registers read as numbers), program keying and running
  handbook_basics.rs, handbook_functions.rs, handbook_registers_and_programming.rs,
  handbook_complex.rs, handbook_matrices.rs, handbook_solve_and_integrate.rs,
  handbook_programs.rs, handbook_complex_programs.rs, handbook_matrix_programs.rs,
  handbook_solve_programs.rs, handbook_integrate_programs.rs,
  measured_entry_sst_and_lu_writes.rs,
  program_files.rs, properties.rs
```

Tests press keys by mnemonic, for example `calc.press_keys("9 ENTER 4 - 6 *")`. Mnemonics name the physical key by its primary label (`sqrt ex 10x yx 1/x CHS / SST GTO SIN COS TAN EEX * R/S GSB RDN x<>y BSP ENTER - ON f g STO RCL . S+ +` and the digits). Multi-digit numbers are separate keys: `1 0`, not `10`.

## Remaining milestones

8. **A prototype front end:** the steps listed under "Milestone 8 steps" above.
9. **SOLVE follows HP's search:** the steps listed under "Milestone 9 steps" below. Done (2026-12-19).

Milestone 9 steps. `math/solve.rs` follows Appendix D and Kahan's article, so roots match the Handbooks but results that depend on the search path do not (checks 73 and 74). HP's original firmware, run in a microcode simulator outside this repository, logs every x that SOLVE tries, and it reproduces checks 72, 73 and 74 exactly. The milestone rebuilds the search from those logs, in small steps that are each checked and reported before the next one starts. Steps 1 to 3 happen in the simulator's folder; nothing in this repository changes.
1. **Logger:** a reusable logger that records, for every call of the function, x, f(x) and the values SOLVE keeps in its hidden registers, and caches each run. Checked when it reproduces checks 72, 73 and 74. Done (2026-12-16): `tools/solve_log.py` in the simulator's folder.
2. **Case library:** about 60 logged cases: the Owner's Handbook and Advanced Functions Handbook examples, constant and nearly constant functions, poles, double roots, minima of |f|, underflow, a single estimate, and complex mode, each with its category. Done (2026-12-16): 127 cases in 10 categories, `tools/solve_cases.py`, frozen in `tools/solve_logs.json`.
3. **Rules,** worked out from the logs with Kahan's article (HP Journal, December 1979) as the guide, each part as a Python model scored against its category's logs:
   - **3a, a sign change found:** how the next x is chosen inside the interval, and when the search stops. Done (2026-12-16): 99.3% of x values digit for digit, the misses one unit in the last digit (`tools/solve_model.py`, notes in `tools/SOLVE_NOTES.md`).
   - **3b, no sign change yet:** the extrapolation, the growing steps, and the far jumps on a flat function (on the constant 1 from 1 and 2 the calls are 1, 2, −99.00000010, −49.00000005, 5001.000010, 2501.000005, …). Structure done (2026-12-17): the first two calls, the registers, the secant, the flat jump and the parabola step; 89% of the calls before a sign change match digit for digit, the rest one unit off in the last digit (two rounding details open).
   - **3c, the ends:** when the search gives up with Error 8 and what it leaves in X, Y and Z, a single estimate, and the order of the first two calls. Done (2026-12-17): the give-up counter, the parabola failure, the final stack of every ending, the stop test, a single estimate and complex mode; every ending of 163 logged runs is right.
   - **3d, rounding details:** the one-unit misses left by 3a and 3b, traced through the firmware's intermediate values. Done (2026-12-17): every logged x of 163 runs is reproduced digit for digit, and so is every ending; free runs from the estimates match the firmware.
4. **Search:** replace the search in `math/solve.rs`, keeping how `exec.rs` drives it, with tests that replay the logs value by value. Done (2026-12-17): every logged run matches given the firmware's f values, and checks 73 and 74 match. A review found 8 of 480 random functions that still take another path (`docs/open-issues.md`).
   - **4b, the rest of the rules:** work out those 8 cases in the simulator and add them to the case library. Done (2026-12-18; oracle 1a6c84b and d5f8626): SOLVE stops only when the next step finds no new point, a step that lands on B and is moved back keeps B and makes the old A the guard, a parabola vertex on A falls back to the midpoint, and one unit below a power of ten is the unit of the smaller numbers (10 moves to 9.999999999). `math/solve.rs` follows them, and 1,439 of the 1,440 random runs match on the emulator itself; the one left differs through eˣ, not the search (`docs/open-issues.md`). The model matches all 179 library runs, the 480 review runs and 960 new random runs.
5. **Hardware:** confirm a few logs on the real HP-15C, for example by halting in the function at each call. Done (2026-12-19): the five SOLVE checks (101–105) in [checks-round5.md](checks-round5.md) match. Check 100 confirms that the calculator's eˣ differs from the emulator's in the last digit next to a rounding tie.

## How each milestone is run

The workflow is in `CLAUDE.md`. In short:
1. Brief `sonnet-coder` with goal, target files, constraints, out-of-scope and verification.
2. Read the diff and rerun verification yourself, and probe behavior with a scratch crate (`hp15c-core` as a `path` dependency).
3. Brief `code-reviewer` with the spec, the full changed-file list (including untracked files) and the session scratchpad as its scratch directory. Re-run any probe a finding rests on.
4. At most two fix rounds, then bring what's left to the user.
5. Commit only when the user asks.

Verification is the default from the `rust-conventions` skill, which covers the `serde` feature (`--all-features`) and builds the documentation with warnings denied. CI (`.github/workflows/ci.yml`) runs the same checks on every pull request and push to `main` that changes more than documentation (`docs/` and the top-level `.md` files), runs the tests on Rust 1.88, the minimum version, and lints the app for the browser.
