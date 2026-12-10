# Examples for 7.1

## Worked example: One package, a library and two binaries

A crate is the unit the compiler works on; a package is what Cargo builds and contains one Cargo.toml. A package can hold at most one library crate and any number of binary crates. Putting the real logic in lib.rs and keeping main.rs thin makes it easy to test, which Chapter 12 does.

## Example 1: One package, a library and two binaries

Cargo discovered three crates from the file layout alone: the library from `lib.rs`, the default binary from `main.rs`, and a second binary from `src/bin/report.rs`. Both binaries call the library by the package name, exactly as an external user would.

## Example 2: A library function and a thin main in one file

The top of the file stands in for `src/lib.rs` so the example fits in one file, but the shape is the professional one: `analyse` is testable logic with no printing, and `main` only connects input and output. Splitting it into `lib.rs` and `main.rs` changes the file layout, plus the `pub` keyword that lets `main.rs` reach into the library, which lesson 7.2 introduces.
