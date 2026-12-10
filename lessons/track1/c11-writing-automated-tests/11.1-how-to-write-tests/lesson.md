# How to write tests

The test attribute, assert!, assert_eq! and assert_ne!, custom failure messages, should_panic with expected text, and tests that return Result.

## Idea

A **test** in Rust is a function annotated with `#[test]`. `cargo test` compiles your code in test mode, runs every test function (in parallel by default), and reports which passed and failed. A test fails when it panics, so checks are macros that panic on failure: `assert!(condition)`, `assert_eq!(left, right)` and `assert_ne!(left, right)`. The `_eq` forms print both values when they differ, which makes failures easy to diagnose; add a custom message after the values: `assert_eq!(total, 30, "total for {items:?}")`.

Tests usually live in a module annotated `#[cfg(test)]` at the bottom of the file, with `use super::*;` to see the code under test. The `cfg(test)` attribute means the module is only compiled for `cargo test`, so tests add nothing to the release binary.

To check that code panics when it should, add `#[should_panic]`, ideally with `expected = "part of the message"` so the test fails if it panics for the wrong reason. Tests can also return `Result<(), E>`: returning `Err` fails the test, and the `?` operator works inside, which is convenient for tests that call fallible functions.

## How

- `#[cfg(test)] mod tests { use super::*; #[test] fn name() { ... } }`.
- `assert!`, `assert_eq!(left, right)`, `assert_ne!`, each with optional format arguments.
- `#[should_panic(expected = "...")]` for code that must panic.
- `fn t() -> Result<(), String>` lets you use `?`; return `Err` to fail.
- Values compared with `assert_eq!` need `PartialEq` and `Debug`.

## Common mistakes

**`assert!(a == b)` instead of `assert_eq!(a, b)`.** You lose the printed values on failure.

**`#[should_panic]` without `expected`.** The test passes even if the code panics for the wrong reason.

**Tests that depend on each other or on run order.** They run in parallel; each must stand alone.

## Key points

- `#[test]` functions run with `cargo test`; a panic means failure.
- `assert_eq!`/`assert_ne!` show both values; add custom messages.
- `#[should_panic(expected = ...)]` tests panics precisely.
- Tests can return `Result` and use `?`.
