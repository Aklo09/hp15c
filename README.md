# hp15c

[![CI](https://github.com/Aklo09/hp15c/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Aklo09/hp15c/actions/workflows/ci.yml)

An emulator of the HP-15C scientific calculator, written in Rust. **Try it in your browser: <https://aklo09.github.io/hp15c/>**

It covers every function on the keyboard: programming, complex numbers, matrices, SOLVE and ∫ included. It reimplements the calculator's behavior and contains no HP code (ROM).

The repository has two parts:
- **`hp15c-core`**, a library that takes key presses and gives the display and the state of the calculator.
- **`hp15c-app`**, the calculator on the screen, for the desktop and the browser.

## Using the app

Open the page above on a computer or a phone; on a phone you can add it to the home screen. Or run it on the desktop:

```sh
cargo run -p hp15c-app --release
```

**Keys:** click or tap them, or type the most used ones:

| Type | Key |
|---|---|
| `0`–`9` `.` `+` `-` `*` `/` `f` `g` | the same key |
| Enter, Backspace, Space | ENTER, ←, R/S |
| `s` `r` `e` `c` | STO, RCL, EEX, CHS |
| `x` `d` | x⇄y, R↓ |

**Panel:** the ☰ button shows or hides the stack, the registers, the flags and the program.

**Programs as text:** the panel's "Program text…" button shows the current program, to copy, and loads one that you paste in.

**Memory:** the app keeps its state when you close it, like the calculator's Continuous Memory. In a browser it is stored in that browser only. After an update that cannot read the old state, your program is still there and the rest starts afresh. The panel's Reset button clears it.

## How faithful it is

The behavior comes from three sources:
- **HP's Handbooks:** the tests run the worked examples of the *HP-15C Owner's Handbook* and the *Advanced Functions Handbook*.
- **An original HP-15C:** more than 100 [keystroke checks](docs/hardware-checks.md) show what it does where the Handbooks are silent.
- **The original firmware, run in a simulator:** it showed how the calculator rounds inside matrices, SOLVE and ∫, so that the emulator can follow it to the last digit.

[Known differences](docs/known-differences.md) lists where the emulator still differs, such as the last digit of some results, and what has not been checked.

## Using the library

The crate is not on crates.io; add it as a path or git dependency. It needs Rust 1.88 or later.

```rust
use hp15c_core::Calculator;

let mut calc = Calculator::new();
// (9 − 4) × 6
calc.press_keys("9 ENTER 4 - 6 *").unwrap();
assert_eq!(calc.display().text, "30.0000");
```

Each word is a key, named after the label on its top, such as `R/S` or `sqrt` for √x. Each digit is a key of its own: `1 0`, not `10`. All the names are in [keys.rs](crates/hp15c-core/src/keys.rs).

### Running programs

A program runs only while you call `step`, so the caller stays in control and can stop it with a key press. `step(1000)` runs up to 1,000 lines and returns whether the program is running, paused by PSE or stopped.

```rust
use hp15c_core::{Calculator, RunState};

let mut calc = Calculator::new();
// Key in LBL A, x², RTN in program mode, then run it with 7 in X.
calc.press_keys("g R/S f SST sqrt g sqrt g GSB g R/S").unwrap();
calc.press_keys("7 f sqrt").unwrap();
while calc.step(1000) != RunState::Stopped {}
assert_eq!(calc.display().text, "49.0000");
```

`save_program` writes the program as text and `load_program` reads it. A line looks as in the Handbook's listings, with an optional comment: `001-42,21,11  # LBL A`. To load a listing from the Handbook, type its line numbers and keycodes. The crate's documentation describes the format; `cargo doc -p hp15c-core --open` shows it.

### Building a front end

`Driver` does the timing that a front end needs. Press keys through it, and call `Driver::tick` with the time once per frame: it runs the program, waits at a PSE and notices a key held for 3 seconds. The `Wake` it returns says when to call again.

These help to draw the calculator:

| For | Use |
|---|---|
| the 11 cells of the display | `Lcd::cells` |
| the labels and the place of a key | `Key::labels`, `Key::position` |
| a key that is held down, as for `f CLEAR PREFIX` | `Driver::hold`, `Driver::release` |

These show more than the real calculator can:

| For | Use |
|---|---|
| the stack and LASTx | `Calculator::stack` |
| a register, and its name | `Calculator::register`, `StorageRegister` |
| a number or matrix written as the display shows it | `Calculator::format` |
| whether a flag is set | `Calculator::flag` |
| an instruction that waits for its argument, such as `STO +` | `Calculator::pending` |
| the program, with the name and the keys of each line | `Calculator::program_lines`, `Op::to_string`, `Op::key_labels` |
| whether the emulator found an error in itself | `Calculator::internal_errors` |

The stack and the registers hold a `Value`, which is a number or a matrix; `Real::try_from(value)` fails for a matrix.

The `serde` feature saves and restores the whole calculator.

## Developing

```sh
cargo test --all-features
```

The app needs a newer Rust than the library, the one that [eframe](https://crates.io/crates/eframe) asks for. On Ubuntu it also needs some system libraries:

```sh
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
```

For the web page, install the browser target and [trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
brew install trunk           # on a Mac; see trunkrs.dev for other systems
cd crates/hp15c-app
trunk serve --release        # then open http://localhost:8080
```

[Architecture](docs/architecture.md) shows how the code is laid out, and [Behavior and design decisions](docs/decisions.md) explains why it does what it does.

## License

The code is under the [MIT license](LICENSE). The app contains the DejaVu Sans font, which has [its own license](crates/hp15c-app/assets/DejaVu-LICENSE.txt).

HP-15C is a trademark of HP Inc. This project is not affiliated with HP or endorsed by it, and it does not include HP's manuals; [docs/reference.md](docs/reference.md) says where to find them.
