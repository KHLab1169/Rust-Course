# anyhow for applications

Use anyhow::Result in binaries, add context to errors with .context and .with_context, create ad-hoc errors with anyhow! and bail!, and print the full chain.

## Idea

Applications have different needs from libraries. The binary is the final caller: it rarely matches on specific error variants; it mostly wants to stop, report clearly what went wrong and why, and exit with an error code. **anyhow** is built for that. **`anyhow::Result<T>`** (an alias for `Result<T, anyhow::Error>`) accepts any error type through `?`, so functions that call several libraries don't need a combined error enum.

The key feature is **context**. `.context("reading settings.toml")` or `.with_context(|| format!("parsing line {n}"))` wraps an error with a message describing what the program was doing, building a chain from high-level intent down to the root cause. Printing with `{:#}` shows the chain on one line; returning the error from `main` prints "Error: ..." with a "Caused by:" list. Context works on `Option` too, turning `None` into a descriptive error.

`anyhow!("...")` creates an ad-hoc error, `bail!("...")` returns one early, and `ensure!(condition, "...")` checks a condition. When a caller does need to inspect a specific error, `err.downcast_ref::<io::Error>()` recovers the original type. The usual split: **thiserror in libraries, anyhow in binaries**.

## How

- `fn main() -> anyhow::Result<()>`; `?` accepts any error type.
- `.context("doing X")?`, `.with_context(|| format!(...))?` on Result and Option.
- `bail!("...")`, `ensure!(cond, "...")`, `anyhow!("...")` for ad-hoc errors.
- `{:#}` prints the chain on one line; returning from main prints "Caused by".
- `downcast_ref::<T>()` to inspect the root cause when needed.

## Common mistakes

**anyhow in a library's public API.** Callers lose the ability to match on errors. Use thiserror there.

**`?` without context in application code.** "No such file or directory" with no file name helps nobody.

**Matching on error message strings.** Use `downcast_ref` or typed errors.

## Key points

- anyhow is for applications: one error type that accepts any error.
- `context`/`with_context` build chains from intent to root cause.
- `bail!`, `ensure!`, `anyhow!` create ad-hoc errors.
- thiserror for libraries, anyhow for binaries.
