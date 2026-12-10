# Debugging, logging and benchmarking

Structured logs with tracing, stepping through code with rust-gdb or rust-lldb (or the editor debugger), benchmarks with criterion, and finding hot spots with flamegraphs.

## Idea

**`tracing`** is Rust's structured logging and diagnostics framework. Instead of formatted strings, you emit **events** with fields: `info!(user_id = 42, items = 3, "order placed")`, and group work in **spans** (`#[instrument]` on a function, or `info_span!("request", id)`) so every event inside carries its context. A **subscriber** decides what to do with them: `tracing_subscriber::fmt()` prints readable lines or JSON, with a level filter from `RUST_LOG` (e.g. `RUST_LOG=info,myapp=debug`). Libraries only emit; the application installs the subscriber.

**Debuggers** remain the fastest way to understand a confusing state. `rust-gdb` and `rust-lldb` wrap gdb/lldb with Rust pretty-printers; most editors (VS Code with CodeLLDB, RustRover) offer breakpoints, stepping and variable inspection on debug builds. `dbg!(expr)` is the quick alternative: it prints the file, line, expression and value to stderr and returns the value.

To make code faster, **measure first**. **criterion** runs benchmarks many times and reports statistically meaningful timings and changes since the last run (`cargo bench`). **Flamegraphs** (`cargo flamegraph`) show where time goes across the whole program. Always profile release builds (`--release`, or `debug = true` in the release profile for symbols).

## How

- `tracing::{info, warn, debug, error}` with fields: `info!(id, ?config, "msg")`.
- `#[instrument]` to create spans automatically, including arguments.
- `tracing_subscriber::fmt().with_env_filter(...)` in `main` only.
- `dbg!(x)` for quick inspection; rust-gdb/rust-lldb or the editor for stepping.
- `cargo bench` with criterion; `cargo flamegraph`; always release mode.

## Common mistakes

**`println!` debugging left in code.** Use tracing with levels, or `dbg!` removed before committing.

**Installing a subscriber in a library.** Only the application chooses how to log.

**Benchmarking debug builds or a single run.** Use release mode and criterion's statistics.

## Key points

- tracing emits structured events inside spans; subscribers format and filter them.
- `#[instrument]` adds context automatically.
- `dbg!` and debuggers inspect state; criterion and flamegraphs measure speed.
- Measure in release mode before optimising.
