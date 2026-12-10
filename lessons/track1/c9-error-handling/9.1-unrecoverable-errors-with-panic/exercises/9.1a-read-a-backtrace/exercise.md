# Read a backtrace

Write a program where main calls a(), a calls b(), and b indexes past the end of a vector. Run it with RUST_BACKTRACE=1 and find your own functions in the output.

## Hints

- On macOS and Linux: RUST_BACKTRACE=1 cargo run. On Windows PowerShell: $env:RUST_BACKTRACE=1; cargo run.
- Look for lines that mention your crate name and src/main.rs.
- The first of your own lines from the top is where to start reading.

## Explanation

Backtraces list every function that was running, innermost first. Skip the standard library frames and look for your own file names. Debug builds give the most useful backtraces because they keep symbols.

## Checklist

- Write a program where main calls a(), a calls b(), and b indexes past the end of a vector
- Run it with RUST_BACKTRACE=1 and find your own functions in the output
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
