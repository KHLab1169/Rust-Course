# Your first Cargo project

Create a project called greeter with cargo new, change main.rs so it prints a greeting of your choice, and run it with cargo run. Then run cargo check and note how much faster it is.

## Hints

- cargo new greeter, then cd greeter.
- Edit src/main.rs; the main function is already there.
- cargo run builds and runs in one step.

## Explanation

Cargo is how almost every Rust project is built, even tiny ones, because it handles dependencies, profiles and tests for you. cargo check skips the slow code generation step, so it is the quickest way to see whether your code compiles.

## Checklist

- Create a project called greeter with cargo new, change main.rs so it prints a greeting of your choice, and run it with cargo run
- Then run cargo check and note how much faster it is
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
