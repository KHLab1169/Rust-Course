# Unrecoverable errors with panic!

When panic! happens, what unwinding means, reading a backtrace with RUST_BACKTRACE=1, and switching to abort in release builds.

## Idea

Rust divides errors into two kinds. **Recoverable** errors, like a missing file or bad input, are expected possibilities and are returned as values with `Result` (next lesson). **Unrecoverable** errors are bugs: a condition that should be impossible, such as an index past the end or a broken invariant. For those, the program **panics**.

A panic happens when you call `panic!("message")` or when code you call panics: indexing out of bounds, `unwrap()` on `None` or `Err`, integer overflow in debug builds, division by zero. By default the panicking thread **unwinds**: it walks back up the stack, running destructors (`Drop`) so resources are released, prints the message with the file and line, and ends. A panic in `main`'s thread ends the program with a non-zero exit code.

To see how the program got there, run with **`RUST_BACKTRACE=1`**: the backtrace lists the chain of function calls, most recent first; look for the first lines that are in your own code. For smaller binaries, a release profile can switch to `panic = "abort"` in `Cargo.toml`, which ends the process immediately without unwinding. Panics are not exceptions to be caught for control flow; they signal bugs to fix.

## How

- `panic!("msg {x}")` for impossible states; `unreachable!()`, `todo!()`, `unimplemented!()` are variants.
- Common hidden panics: `v[i]`, `unwrap`, `expect`, overflow in debug, divide by zero.
- `RUST_BACKTRACE=1 cargo run` shows the call chain; read from the top for your own frames.
- Unwinding runs `Drop` code; `panic = "abort"` in `[profile.release]` skips it.
- Use `Result` for expected failures; panic for bugs.

## Common mistakes

**Panicking on expected failures** like missing files or bad input. Return a `Result`.

**`unwrap()` without thought.** When it fails the message is generic. Use `expect("why this can't fail")` or handle the error.

**Using `catch_unwind` as try/catch.** Panics are for bugs, not for control flow.

## Key points

- Panics signal bugs: unrecoverable, impossible states.
- Unwinding runs destructors; the message shows the file and line.
- `RUST_BACKTRACE=1` shows the call chain.
- Expected failures belong in `Result`, not panics.
