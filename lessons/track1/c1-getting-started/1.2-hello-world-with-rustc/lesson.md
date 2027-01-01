# Hello, world with rustc

Write a main function, print with the println! macro, compile a single file with rustc, and run the program that rustc produces.

## Idea

Every Rust program starts at a function called `main`. `fn main() { ... }` declares it: `fn` introduces a function, the parentheses hold parameters (none here), and the body sits in curly braces. Inside, `println!("Hello, world!");` prints a line. The `!` means `println!` is a **macro**, not a function: macros generate code at compile time, which lets `println!` check its format string and arguments before the program ever runs. Statements end with a semicolon.

Rust is a **compiled** language. `rustc main.rs` reads the source, checks it thoroughly (types, ownership, borrowing) and produces a native executable, `main` (or `main.exe` on Windows), that runs without Rust installed. Compiling and running are separate steps: you can give the executable to someone else and they run it directly. The compiler's checks are strict, and its error messages are famously helpful: they point at the exact spot, explain the problem and often suggest the fix.

Formatting with `println!` uses placeholders: `{}` for a value's user-facing form, `{:?}` for its debug form, and you can put variable names directly inside the braces: `println!("{name} is {age}")`. Code style is standardised by `rustfmt`: four spaces of indentation and braces on the same line.

## How

- `fn main() { ... }` is the entry point.
- `println!` prints with a newline; `print!` without; `eprintln!` to standard error.
- Placeholders: `{}`, `{:?}`, `{name}`, `{:.2}` for two decimals, `{:>8}` to right-align.
- `format!` takes the same text and placeholders as `println!`, but gives the text back as a `String` instead of printing it: `format!("{name} is {age}")`.
- Compile with `rustc main.rs`; run `./main` (Windows: `.\main.exe`).
- Format with `rustfmt main.rs` (or `cargo fmt` in projects).
- `let name = "Ferris";` gives a value a name, so `println!("Hello, {name}!")` can print it. Chapter 2 and lesson 3.1 cover variables properly.

## Common mistakes

**Forgetting the `!`.** `println("hi")` looks for a function that does not exist.

**Expecting to run the `.rs` file directly.** Compile it first, then run the executable.

**Ignoring the compiler's suggestions.** Its "help:" lines usually contain the fix.

## Key points

- `fn main` is where a program starts; `println!` is a macro that prints.
- Format placeholders: `{}`, `{:?}`, `{name}`, with width and precision specs.
- `rustc` compiles to a native executable that runs on its own.
- Mistakes in format strings are caught at compile time.
