# Recap: Getting started

## Summary

- rustup installs and updates Rust; rustc compiles; cargo builds, runs, tests and manages dependencies.
- Every program starts in fn main, and println! is a macro that prints a line with {} placeholders.
- cargo new creates a project with Cargo.toml and src/main.rs; cargo run builds and runs it.
- cargo check is the fast way to find compile errors; cargo build --release makes the optimised program.
- Compiler errors show the file, line and column with arrows; read them top to bottom.

## Functions

| Call | What it does |
| --- | --- |
| rustup update | Update to the latest stable toolchain. |
| rustup doc | Open the documentation installed with Rust. |
| rustc file.rs | Compile one file into a program. |
| cargo new name | Create a new project. |
| cargo run | Build and run the project. |
| cargo check | Check that the code compiles without building a program. |
| cargo build --release | Build an optimised program into target/release. |
| println!("{}", x) | Print a line with values filled into the {} placeholders. |

## Next

The next chapter builds a complete small game, so you see variables, input, crates and loops working together before each one is explained in detail.
