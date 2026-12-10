# Examples for 14.1

## Worked example: A documented function with a doc test

cargo doc --open builds HTML documentation from these comments. The code in the Examples block runs as a test with cargo test, so the documentation can never quietly go out of date. In Cargo.toml, a [profile.release] section can change settings such as opt-level, lto or panic.

## Example 1: Customising profiles

Only the settings you list change; everything else keeps the profile's defaults. The dev tweak speeds up test runs that do heavy computation, while the release settings trade build time for a smaller, faster binary. `panic = "abort"` means destructors do not run on panic, which is fine for many command-line tools.

## Example 2: A documented function whose examples are tested

The `//!` line documents the crate and the `///` block documents `split`, with Examples and Panics sections. In a real crate named `bills`, `cargo test` would also compile and run the example inside the doc comment as a doc test, so the documented output can never drift from the real behaviour. Here the unit tests run.
