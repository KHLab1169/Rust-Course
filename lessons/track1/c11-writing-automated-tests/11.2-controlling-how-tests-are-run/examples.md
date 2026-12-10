# Examples for 11.2

## Worked example: cargo test options

Options before -- go to cargo, options after it go to the test binary. Tests run in parallel threads by default, so tests that share a file or port must use different names or run with one thread.

## Example 1: Ignored tests and captured output

Two tests ran and passed, and the slow one was reported as ignored with its reason instead of running. The `println!` inside the passing test was hidden; run with `-- --show-output` to see it, or `-- --ignored` to run only the slow test. Tests ran one at a time here; by default they would run in parallel.

## Example 2: Selecting tests from the command line

A filter runs only matching tests and reports how many were filtered out. `--ignored` runs just the slow tests, and `--show-output` reveals what passing tests printed, grouped per test. Options before `--` are for Cargo; options after it go to the test binary.
