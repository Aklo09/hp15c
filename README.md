# hp15c

An HP-15C scientific calculator emulator in Rust. It reimplements the calculator's behavior directly, with no ROM or CPU emulation, and is checked against the worked examples in the *HP-15C Owner's Handbook*.

The repository holds the core library, `hp15c-core`: key presses in, display text and machine state out. A prototype desktop app, `hp15c-app`, is built on it; other front ends can be built the same way.

```rust
use hp15c_core::Calculator;

let mut calc = Calculator::new();
// (9 - 4) × 6
calc.press_keys("9 ENTER 4 - 6 *").unwrap();
assert_eq!(calc.display().text, "30.0000");
```

Keys are named by their primary label, separated by spaces. Type a multi-digit number as separate keys: `1 0`, not `10`. The full list of key names is in `crates/hp15c-core/src/keys.rs`.

## Status

Done:
- **Basics:** number entry, the stack, storage registers and the FIX/SCI/ENG display.
- **Functions:** the scientific, conversion, probability and statistics functions.
- **Programming:** program mode and editing, running programs, subroutines, conditional tests, flags, loop counters and indirect addressing.
- **Complex numbers:** complex mode, the imaginary stack and the complex functions.
- **Matrices:** dimensions and elements, arithmetic, inverse, determinant, transpose, norms, solving AX = B, and complex matrices.
- **SOLVE and ∫:** finding a root of a function that a program computes, and integrating one with an uncertainty for the result. Each can run inside the other's function.

That covers every function on the keyboard.

**Checked on a real HP-15C:** 105 keystroke checks in five rounds on an original HP-15C settled most of the behaviors the Handbooks leave open. Each is recorded with its result in [docs/measurements.md](docs/measurements.md) and in the files for rounds [3](docs/checks-round3.md), [4](docs/checks-round4.md) and [5](docs/checks-round5.md). [docs/open-issues.md](docs/open-issues.md) lists the known differences, such as the last digit of some results, and the few details that are inferred or could not be checked.

The milestone plan is in [docs/plan.md](docs/plan.md).

## Running the app

Open <https://aklo09.github.io/hp15c/> in a browser, also on a phone, where it can be added to the home screen. Or run the desktop app:

```sh
cargo run -p hp15c-app --release
```

To build the web page yourself you need the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and [trunk](https://trunkrs.dev) (on a Mac: `brew install trunk`):

```sh
cd crates/hp15c-app
trunk serve --release        # then open http://localhost:8080
trunk build --release        # or write the page to target/web
```

Click the keys, or type the most used ones: the digits, `.`, `+ - * /`, Enter, Backspace (←), `f`, `g`, `s` (STO), `r` (RCL), `e` (EEX), `c` (CHS), `x` (x⇄y), `d` (R↓) and Space (R/S). The ☰ button opens and closes the panel, which stands beside the calculator in a wide window, below it in a tall one, and over it on a phone held sideways. It shows the stack, LASTx, the registers, the flags 0 to 9 (a set flag is bright), the instruction waiting for its argument and the program listing. The state is kept between runs, as the calculator's Continuous Memory keeps it (in a browser, in that browser's local storage); the panel's Reset button clears it. The Program text button opens a window that shows the program as text and loads one pasted in.

## Programs

Programs run a few lines at a time: `Calculator::step(max_ops)` returns whether the program is still running, paused by PSE or stopped, so a front end stays responsive and can stop a program with a key press.

```rust
use hp15c_core::{Calculator, RunState};

let mut calc = Calculator::new();
// Key in LBL A, x², RTN in program mode, then run it with 7 in X.
calc.press_keys("g R/S f SST f sqrt g sqrt g GSB g R/S").unwrap();
calc.press_keys("7 f sqrt").unwrap();
while calc.step(1000) != RunState::Stopped {}
assert_eq!(calc.display().text, "49.0000");
```

Programs can be saved as text and loaded back with `Calculator::save_program` and `Calculator::load_program`, which the real calculator cannot do. The text follows the Owner's Handbook listings, for example `001-42,21,11  # LBL A`, so a listing from the Handbook can be typed in and loaded: copy the line numbers and keycodes, and leave out the key names the Handbook prints beside them, or put them after a `#`. The format is described in [docs/decisions.md](docs/decisions.md#program-files).

## For front ends

A front end can show more than the real display has room for. Apart from the key labels, these additions are not on the calculator; `display()` stays as the HP-15C shows it.

- `Calculator::format(value)` formats any number or matrix descriptor as the display formats X, so Y, Z, T and LASTx (`stack`), registers (`register`, `register_by_number`) and matrix elements (`matrix`) can be shown the calculator's way.
- `Calculator::stack(StackRegister::Y)` and `register(reg)` return a `Value`, a number or a matrix descriptor. `as_number()` gives the number, or `None` for a descriptor.
- An instruction (`Op`, from `program_lines()`) has a name, `op.to_string()`, and the keys that key it in, `op.keys()` and `op.key_labels()`:

```rust
use hp15c_core::Calculator;

let mut calc = Calculator::new();
// In P/R mode, key in LBL .2.
calc.press_keys("g R/S f SST . 2").unwrap();
let op = calc.program_lines()[0];
assert_eq!(calc.display().text, "001-42,21, .2");
assert_eq!(op.to_string(), "LBL .2");
assert_eq!(op.key_labels(), ["f", "LBL", ".", "2"]);
```

- `Key::labels()` gives the labels printed on a key (`primary`, `gold`, `blue`, and the shared gold `bracket` over the four CLEAR keys), and `Key::position()` gives its row, column and height, so a front end can draw the keyboard.
- `Display::cells()` splits the display into its 11 LCD cells (the sign and ten digits), each a character with the `.` or `,` that follows it.
- `Calculator::pending()` gives the instruction waiting for its argument, which the real calculator shows nowhere. Its `to_string()` writes it like an instruction's name, such as `STO + .` or `GTO CHS 01`.
- `Calculator::hold(key)` and `release()` let a key go down and up at different times. While it is held the display shows what an HP-15C shows then: the 10 mantissa digits for `f CLEAR PREFIX`, the memory status for MEM, the program line for SST. A front end that keeps a key held for about 3 seconds calls `hold_timeout()`. `press` is a whole keystroke.
- `Driver` does the timing for a front end, which only passes in the time: press keys through `Driver::press`, `hold` and `release` instead of the `Calculator` methods, and call `Driver::tick` once per frame. It runs a program a few hundred lines at a time, waits one second at a PSE and calls `hold_timeout()` after 3 seconds. The `Wake` it returns says when to call again.
- `Reg::indirect_name(n)` names the register that `register_by_number(n)` reads: `R3`, `R.3` or `R20`.
- `Calculator::flag(digit)` tells whether flag 0 to 9 is set. The calculator shows only flags 8 and 9 (the C annunciator and the blinking display); 0 to 7 are visible only to a program's `F?`.
- `Calculator::internal_errors()` counts the emulator's own invariant failures in a release build, so a front end can offer a bug report.

## Building

```sh
cargo test
cargo test --all-features   # includes the serde feature
```

The core library needs Rust 1.88 or later; the app needs the newer Rust that eframe asks for. On Linux the app also needs the X11 and Wayland development libraries that eframe lists (on Ubuntu: `libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev`).

The `serde` feature makes `Calculator` serializable, so a front end can save and restore the whole machine state.

The crate is not on crates.io. To use it, add it as a path or git dependency.

## License

This project is not affiliated with or endorsed by HP. HP-15C is the name of HP's calculator, used here to say what the program emulates.

MIT. See [LICENSE](LICENSE). The app bundles the DejaVu Sans font, under its own licence in `crates/hp15c-app/assets/DejaVu-LICENSE.txt`.

HP-15C is a trademark of HP Inc. This project is not affiliated with or endorsed by HP. The HP manuals are not included; see [docs/reference.md](docs/reference.md).
