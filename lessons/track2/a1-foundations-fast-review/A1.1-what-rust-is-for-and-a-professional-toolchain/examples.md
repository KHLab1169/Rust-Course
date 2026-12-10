# Examples for A1.1

## Worked example: The daily toolchain

Rust's tooling is part of the language experience. Running fmt, clippy and test before every commit (or in CI) catches most problems before a reviewer ever sees them.

## Example 1: Clippy and rustfmt catching real problems

Clippy flagged four non-idiomatic patterns, each with a suggested fix, and `cargo clippy --fix` applied them while `cargo fmt` normalised the layout. Running both in CI (with `-D warnings` to fail on any lint) keeps a codebase consistent without arguments in review. Output abridged from a real run.

## Example 2: The same function, idiomatic, and why it matters

Taking `&[f64]` instead of `&Vec<f64>` lets the function accept vectors, arrays and sub-slices, and `iter().sum()` replaces the manual index loop with no bounds checks to get wrong. The "-0" for an empty slice is a floating-point quirk: float sums start from negative zero, so that summing only negative zeros stays negative. These are exactly the changes Clippy suggested, and they make the API more useful as well as more idiomatic.
