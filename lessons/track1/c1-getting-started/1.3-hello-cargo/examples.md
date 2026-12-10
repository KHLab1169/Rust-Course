# Examples for 1.3

## Worked example: A Cargo project from start to finish

cargo new makes the folder, a Cargo.toml manifest, src/main.rs and a git repository. cargo check only checks that the code compiles, which is much faster than a build, so use it while you write. cargo build --release turns on optimisations and puts the program in target/release.

## Example 1: A Cargo project from start to finish

`cargo new` produced a manifest and a ready-to-run program. `cargo run` compiled and ran it in one step, `cargo check` verified the code without building an executable (notice how much faster), and the release build landed in its own folder. Recorded on a real machine.

## Example 2: Your Cargo.toml, read at compile time

Cargo hands the `[package]` name and version from Cargo.toml to the compiler, and `env!` writes them into the program. `file!()` is the source file being compiled. Change `version` in Cargo.toml and `cargo run` again: Cargo notices the change, rebuilds, and the program prints the new number.
