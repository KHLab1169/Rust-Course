# Examples for 2.2

## Worked example: Adding and using rand

cargo add rand@0.9 (or editing Cargo.toml by hand) adds the dependency, and the next build downloads it. Cargo.lock then records the exact version so every build uses the same one. 1..=100 is a range that includes 100. Values can go straight inside the braces, as in {secret_number}.

## Example 1: A secret number from the rand crate

The numbers differ on every run, so the example prints facts that are always true: each value is inside its range. `1..=6` includes 6, while `0.0..1.0` stops just below 1. `rand::random()` produces whatever type you ask for, here an `f64`. The crate was declared in Cargo.toml as `rand = "0.9"`.

## Example 2: Cargo.toml and what Cargo.lock records

`Cargo.toml` states the range you accept; `Cargo.lock` records the exact versions chosen, including crates you never named (rand's own dependencies). Commit the lock file for applications so every build uses the same code.
