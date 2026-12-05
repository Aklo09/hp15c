# hp15c

An HP-15C scientific calculator emulator in Rust. It reimplements the calculator's behavior directly, with no ROM or CPU emulation, and is checked against the worked examples in the *HP-15C Owner's Handbook*.

The repository holds the core library, `hp15c-core`: key presses in, display text and machine state out. It has no user interface; a terminal, GUI or WASM front end can be built on top of it.

```rust
use hp15c_core::Calculator;

let mut calc = Calculator::new();
// (9 - 4) × 6
calc.press_keys("9 ENTER 4 - 6 *").unwrap();
assert_eq!(calc.display().text, "30.0000");
```

Keys are named by their primary label, separated by spaces. Type a multi-digit number as separate keys: `1 0`, not `10`. The full list of key names is in `crates/hp15c-core/src/keys.rs`.

## Status

Done: number entry, the stack, storage registers, the FIX/SCI/ENG display, and the scientific, conversion, probability and statistics functions.

Not done yet: programming, complex numbers, matrices, SOLVE and ∫. The milestone plan is in [docs/plan.md](docs/plan.md), and behavior still to check against real hardware is in [docs/open-issues.md](docs/open-issues.md).

## Building

```sh
cargo test
cargo test --all-features   # includes the serde feature
```

The `serde` feature makes `Calculator` serializable, so a front end can save and restore the whole machine state.

The crate is not on crates.io. To use it, add it as a path or git dependency.

## License

MIT. See [LICENSE](LICENSE).

HP-15C is a trademark of HP Inc. This project is not affiliated with or endorsed by HP. The HP manuals are not included; see [docs/reference.md](docs/reference.md).
