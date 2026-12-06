---
name: rust-conventions
description: Rust conventions, default verification command and review hazards for this workflow. Use when writing, changing or reviewing Rust code (a project with a Cargo.toml).
---

# Rust Conventions

These rules apply to any Rust work in this workflow. The coder follows "Writing Code", "Documentation" and "Verification"; the reviewer checks changes against "Writing Code" and "Review Hazards", reports departures from "Documentation" as minor suggestions, and sets up probes as "Probes" describes.

## Writing Code
- **Error types:** Use `thiserror` in library crates and `anyhow` in application (binary) crates.
- **No `unwrap`/`expect` outside tests:** In non-test code, propagate errors with `?` or handle them explicitly.
- **No `unsafe`:** Do not write `unsafe` code unless the brief states that the user has explicitly allowed it for this task. If the task seems to need it, stop and report it as a blocker with the reason.
- **Formatting:** `cargo fmt` is required. Run `cargo fmt --all` after making changes and before verification, even when the brief supplies its own verification command.

## Documentation
The `doc-writing` skill covers readability. This is the Rust format:
- Use `///` on public items and `//!` for module and crate docs. Start with a one-sentence summary.
- Add an `# Errors` section to a function that returns `Result`, saying when it fails.
- Add a `# Panics` section if the function can panic, and a `# Safety` section to any `unsafe fn`.
- Put usage examples under `# Examples`. They are compiled and run by `cargo test`, so they must pass.

## Verification
Use the verification command from the brief when it gives one. If the brief gives none, or says to use the toolchain default, run this from the crate or workspace root and fix any failures before reporting completion:

```
cargo fmt --all -- --check && cargo clippy --all-features -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D unsafe_code && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-features
```

The first `clippy` run covers non-test code only and enforces the `unwrap`/`expect` and `unsafe` rules above; the second covers tests, where `unwrap` and `expect` are allowed. `--all-features` makes all three runs include the code behind optional features, such as the `serde` validators and their tests. If the brief states that the user allowed `unsafe` for this task, leave out `-D unsafe_code`. The same checks run in CI (`.github/workflows/ci.yml`), with a build on the minimum Rust version, 1.88.

## Review Hazards
When reviewing Rust changes, check for:
1. **Panics in library code:** `unwrap`, `expect`, `panic!`, unchecked indexing or slicing, and arithmetic that can overflow or divide by zero.
2. **Lossy `as` casts:** Numeric casts that can truncate, wrap, or change sign; prefer `From`/`TryFrom`.
3. **Async blocking:** Blocking calls inside async code, or a lock guard held across an `.await`.
4. **Unjustified `unsafe`:** Any `unsafe` block without a `// SAFETY:` comment explaining why it is sound.
5. **Silenced lints:** `#[allow(...)]` attributes added only to make clippy pass.

## Probes
A probe is a throwaway program the reviewer writes to see what the code does at runtime. For Rust:
- Create a separate binary crate in a directory outside the repository.
- In its `Cargo.toml`, add an empty `[workspace]` table, so that cargo does not attach the probe to a workspace in a parent directory, and depend on the crate under review by absolute path: `<crate> = { path = "<absolute path>" }`.
- Call the code from `src/main.rs`, print the results, and run it with `cargo run --quiet`.
