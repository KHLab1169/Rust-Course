# Hello, Cargo

Create a project with cargo new, look at Cargo.toml and the src folder, and use cargo build, cargo run, cargo check and cargo build --release.

## Idea

Real projects use **Cargo**, Rust's build system and package manager. `cargo new hello_cargo` creates a folder with a `Cargo.toml` manifest (the package's name, version, edition and dependencies), a `src/main.rs` with a hello-world program, and a fresh git repository with a `.gitignore`. From then on, Cargo builds the right files with the right flags, and downloads and compiles any **crates** (libraries) you depend on.

Four commands cover daily work. `cargo build` compiles into `target/debug/`. `cargo run` builds if needed and runs the program. `cargo check` only checks that the code compiles, without producing an executable, which is much faster and ideal while writing code. `cargo build --release` compiles with optimisations into `target/release/`; it takes longer to build but the program runs much faster, so it is what you measure and ship.

Cargo also creates `Cargo.lock`, which records the exact versions of every dependency, so builds are reproducible. The `target/` folder holds build output and is ignored by git. Other everyday commands: `cargo fmt` formats the code, `cargo clippy` runs the linter, `cargo test` runs tests and `cargo doc --open` builds documentation for your project and its dependencies.

## How

- `cargo new name` (binary) or `cargo new --lib name` (library).
- `cargo check` while coding; `cargo run` to try it; `cargo build --release` to ship or benchmark.
- Pass arguments to your program after `--`: `cargo run -- input.txt`.
- `Cargo.toml` is yours to edit; `Cargo.lock` is managed by Cargo (commit it for programs).
- `cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc --open`.

## Common mistakes

**Using `cargo build` while writing code.** `cargo check` is much faster for "does it compile?".

**Benchmarking a debug build.** Debug builds can be ten times slower. Measure with `--release`.

**Committing `target/`.** It is build output; Cargo's `.gitignore` already excludes it.

## Key points

- `cargo new` sets up a package: Cargo.toml, src/main.rs and git.
- `check` to verify, `run` to try, `build --release` to ship.
- Cargo.lock pins exact dependency versions.
- `cargo fmt`, `clippy`, `test` and `doc` are part of the daily toolkit.
