# What Rust is for, and a professional toolchain

Why teams choose Rust (memory safety without a garbage collector, speed, fearless concurrency, great tooling), and setting up rust-analyzer, rustfmt, clippy and the Playground for daily work.

## Idea

Teams choose Rust for a specific combination: **memory safety without a garbage collector**, performance on par with C and C++, **fearless concurrency** (data races are compile errors), and first-class tooling. Use-after-free, double free, null dereferences and buffer overflows, which cause a large share of security vulnerabilities in C and C++ code, are ruled out at compile time in safe Rust. That is why Rust shows up in operating systems, browsers, cloud infrastructure, command-line tools, embedded devices and WebAssembly.

The trade-off is a steeper learning curve and slower compile times: the compiler asks you to make ownership and error handling explicit up front. In exchange, refactoring is safer, and "if it compiles, it usually works" becomes a practical experience rather than a slogan.

A professional setup is the same everywhere: **rustup** for toolchains, **cargo** for building and dependencies, **rust-analyzer** in the editor, **rustfmt** for formatting (`cargo fmt`), **Clippy** for lints (`cargo clippy -- -D warnings` in CI), and `cargo test` and `cargo doc`. Add `cargo-watch` or `bacon` to re-check on every save, and `cargo audit` or `cargo deny` to check dependencies for known vulnerabilities and licences.

## How

- Install with rustup; editor with rust-analyzer.
- `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, `cargo doc --open` daily.
- `cargo check` (or `bacon`/`cargo watch`) for instant feedback.
- `cargo audit` / `cargo deny` for dependency vulnerabilities and licences.
- CI runs fmt check, clippy and tests on every push.

## Common mistakes

**Skipping Clippy.** It catches bugs and teaches idioms; run it in CI with `-D warnings`.

**Fighting the borrow checker with clones everywhere.** Learn the ownership patterns instead (module A03).

**Judging Rust by compile errors in week one.** The errors are the safety checks other languages skip.

## Key points

- Rust offers memory safety without GC, C-like speed and compile-time data-race freedom.
- The cost is a learning curve and longer compiles.
- Daily tools: cargo, rust-analyzer, rustfmt, Clippy, cargo test/doc.
- Audit dependencies and enforce fmt and Clippy in CI.
