# Refactoring for modularity and errors

Move argument parsing into a Config struct with a build function that returns Result, move the logic into run returning Result<(), Box<dyn Error>>, and move both into lib.rs so main stays tiny.

## Idea

The refactoring separates **concerns**. Argument parsing moves into a `Config` struct with a `build` function: `Config::build(&args) -> Result<Config, &'static str>`. It checks there are enough arguments and returns `Err("not enough arguments")` instead of panicking. Grouping `query` and `file_path` in a struct also documents that they belong together.

The program logic moves into **`run(config) -> Result<(), Box<dyn Error>>`**: read the file with `?`, search, print. `Box<dyn Error>` means "any kind of error", so `run` can propagate I/O errors (and later others) with `?` without defining an error type yet.

`main` becomes a thin shell: build the config, call `run`, and turn any error into a message on standard error and a non-zero exit code with **`process::exit(1)`**. `unwrap_or_else(|err| { ...; process::exit(1) })` handles the config error in one expression, and `if let Err(e) = run(config)` handles the run error. Finally, `Config` and `run` move into **`src/lib.rs`**, so they can be tested, while `src/main.rs` keeps only the wiring. This structure (parse, run, report) suits almost every command-line program.

## How

- `struct Config { query: String, file_path: String }` with `fn build(args: &[String]) -> Result<Config, &'static str>`.
- `fn run(config: Config) -> Result<(), Box<dyn Error>>` with `?` inside.
- `main`: `Config::build(&args).unwrap_or_else(|e| { eprintln!(...); process::exit(1) })`.
- `if let Err(e) = run(config) { eprintln!(...); process::exit(1); }`.
- Move `Config` and `run` to `lib.rs`; `main.rs` keeps the wiring.

## Common mistakes

**Panicking on user mistakes.** Return errors and print usage.

**Error messages on stdout.** They mix with real output. Use `eprintln!`.

**Exiting with 0 after an error.** Scripts think it succeeded. Use `process::exit(1)`.

## Key points

- `Config::build` validates arguments and returns a Result.
- `run` holds the logic and propagates errors with `?` into `Box<dyn Error>`.
- `main` only wires things up and reports errors with a non-zero exit code.
- Logic in `lib.rs`, wiring in `main.rs`.
