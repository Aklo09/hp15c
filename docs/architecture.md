# Architecture

The repository is a Cargo workspace with two crates:

- **`crates/hp15c-core`** is the calculator, without a user interface. Its public API is what `lib.rs` re-exports, plus the functions in `math`.
- **`crates/hp15c-app`** is the calculator on the screen, for the desktop and the browser. It draws and forwards keys, and holds no calculator rules.

[decisions.md](decisions.md) explains why the code behaves as it does.

## From a key to the display

1. **A key** reaches `Calculator::press`, or `hold` and `release` (`keyboard.rs`).
2. **The parser** collects keys until they form one instruction, an `Op` (`parser.rs`).
3. **The instruction** is recorded as a program line in P/R mode (`program.rs`) and run otherwise (`apply.rs`).
4. **The display** is worked out from the state whenever `Calculator::display` is called (`view.rs`, `display.rs`).

A running program takes its `Op`s from program memory instead of the parser, and goes on from step 3. SOLVE and ∫ use the same path: `exec.rs` runs the function as a program, and hands each value to the search or the integration.

## `hp15c-core`

**The calculator**

| File in `src/` | Contents |
|---|---|
| `lib.rs` | `Calculator`, the crate's documentation and its public names |
| `keyboard.rs` | key presses, holds and releases |
| `apply.rs` | running one instruction |
| `exec.rs` | running programs, the return stack, and driving SOLVE and ∫ |
| `view.rs` | the display and the read-only getters |
| `persist.rs` | saved state and its checks; saving and loading programs |
| `driver.rs` | timing for a front end |

**Keys and instructions**

| File in `src/` | Contents |
|---|---|
| `keys.rs` | the 39 keys, with their names, printed labels and positions |
| `op.rs` | `Op`, one complete instruction |
| `parser.rs` | from keys to an `Op` |
| `direct.rs` | the table of instructions that one key completes |
| `pending.rs` | the instruction that waits for its argument |
| `op_text.rs`, `listing.rs` | the name, the keys and the keycodes of an `Op` |
| `program_text.rs` | programs as text |

**State**

| File in `src/` | Contents |
|---|---|
| `number.rs` | `Real`, the 10-digit decimal |
| `digit.rs` | `Digit`, a number from 0 to 9 |
| `entry.rs` | the number being keyed in |
| `stack.rs` | both stacks, LASTx and stack lift |
| `memory.rs` | the data registers and the shared register pool |
| `storage.rs` | what STO, RCL, ISG and the rest address |
| `flags.rs` | flags 0–9 |
| `program.rs` | program lines and the current line |
| `matrix.rs`, `matrix_ops.rs` | matrices and descriptors; the operations on them |
| `display.rs` | number formats, LCD cells and annunciators |
| `error.rs` | errors 0–11 |
| `invariant.rs` | fallbacks for conversions that cannot fail |

**Mathematics**

| File in `src/math/` | Contents |
|---|---|
| `sci.rs`, `angle.rs`, `conv.rs`, `prob.rs`, `stats.rs`, `complex.rs` | the calculator's functions |
| `wide.rs` | the 13-digit arithmetic inside matrices, SOLVE, ∫ and the radius of →P |
| `linalg.rs` | matrix arithmetic |
| `solve.rs`, `integrate.rs` | the search of SOLVE and the method of ∫ |
| `accumulator.rs` | an exact sum, for tests only |

## `hp15c-app`

| File | Contents |
|---|---|
| `src/main.rs`, `src/web.rs` | the entry points for the desktop and the browser |
| `src/app.rs` | the application: held keys, saved state and the window |
| `src/layout.rs` | the size of the calculator and the place of the panel |
| `src/display.rs`, `src/keyboard.rs`, `src/panel.rs` | the LCD, the keys and the side panel |
| `src/segments.rs` | the seven-segment characters of the LCD |
| `src/fonts.rs` | the font for the symbols on the labels |
| `src/window_tests.rs` | tests that run the app without a window |
| `index.html`, `Trunk.toml`, `web/` | the web page, its build, and the icon and manifest for a phone |

## Tests

The integration tests in `crates/hp15c-core/tests/` press keys by name and read the display:

- **`handbook_*.rs`** run the worked examples of the two Handbooks.
- **`held_keys.rs` and `measured_entry_sst_and_lu_writes.rs`** repeat [checks on a real calculator](hardware-checks.md).
- **`linalg_firmware.rs` and `solve_firmware.rs`** compare with results of the original firmware.
- **`program_files.rs`** saves and loads programs.
- **`properties.rs`** presses pseudo-random keys and checks that every state they reach can be saved and loaded.

Continuous integration runs them on stable Rust and on 1.88, the oldest version the library supports. It also lints the app for the browser and, on `main`, publishes the web page.
