# Custom error types by hand

An error enum with one variant per failure, implementing Display and std::error::Error, From conversions so ? works, and exposing the underlying cause with source.

## Idea

Good error handling starts with a good **error type**. For a library or a module with distinct failure modes, define an **enum with one variant per failure**: `ConfigError::Io(io::Error)`, `ConfigError::Parse { line: usize, message: String }`, `ConfigError::Missing(&'static str)`. Callers can `match` on it and react differently to each case: retry an I/O error, show the line number for a parse error.

To be a proper error, the type implements **`Display`** (the human-readable message, without a trailing period and without repeating the cause) and **`std::error::Error`**, whose **`source()`** method returns the underlying error, so tools can print the whole chain: "failed to load config: cannot read settings.toml: No such file or directory". `Debug` is derived.

**`From` implementations** let the `?` operator convert automatically: `impl From<io::Error> for ConfigError` means a `fs::read_to_string(path)?` inside a function returning `Result<_, ConfigError>` wraps the I/O error in the right variant with no extra code. Writing all this by hand once makes clear what the `thiserror` crate (next lesson) generates for you.

## How

- `#[derive(Debug)] enum MyError { Io(io::Error), Parse { line: usize, msg: String }, ... }`.
- `impl Display` with a concise message; don't repeat the source's message.
- `impl std::error::Error` with `source()` returning the wrapped error.
- `impl From<io::Error> for MyError` so `?` converts automatically.
- Walk the chain with `source()` to print full context.

## Common mistakes

**One string error for everything.** Callers can't react to specific failures. Use an enum.

**Display messages that repeat the cause.** Chains then print it twice; let `source()` carry it.

**`map_err` everywhere.** Implement `From` for common conversions so `?` does it.

## Key points

- An error enum with a variant per failure lets callers match.
- Implement Display (message) and Error (with `source()`).
- `From` impls let `?` convert automatically.
- Walk `source()` to print the full error chain.
