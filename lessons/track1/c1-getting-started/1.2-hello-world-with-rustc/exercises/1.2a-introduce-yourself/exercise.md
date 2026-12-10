# Introduce yourself

Write a program that prints three lines, your name, your city and one reason you are learning Rust. Compile it with rustc and run it.

## Hints

- Each println! call prints one line.
- Text goes inside double quotes, and each statement ends with a semicolon.
- Compile with rustc hello.rs and run the program that appears next to the file.

## Explanation

rustc turns the .rs file into a native program that runs without Rust installed. Forgetting the semicolon or the ! after println is the most common first error; the compiler message points at the exact spot.

## Checklist

- Write a program that prints three lines, your name, your city and one reason you are learning Rust
- Compile it with rustc and run it
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
