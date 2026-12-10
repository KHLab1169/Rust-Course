# Find the gaps in a CI workflow

Write ci_gaps(workflow) that reviews a GitHub Actions workflow for a Rust project and lists what's missing from the usual quality bar.

Specification:
- workflow is the YAML text. Look at the lines that run commands (lines whose trimmed text starts with "run:" or "- run:"); ignore comments (lines starting with #).
- Return the missing checks, in this order, as a Vec<&'static str>:
- "format" unless a run line contains cargo fmt and --check
- "lint" unless a run line contains cargo clippy and -D warnings
- "test" unless a run line contains cargo test
- "checkout" unless any line contains actions/checkout

Examples:
- a workflow with checkout, cargo fmt --check, cargo clippy -- -D warnings and cargo test returns []
- one with only checkout and cargo build returns ["format", "lint", "test"]

Edge cases: cargo clippy without -D warnings still counts as missing "lint" (warnings would pass CI); a commented-out step doesn't count.

## Hints

- Trim every line, drop the comments, and keep the run lines in their own Vec.
- A small closure has_run(a, b) checks for a line containing both pieces.
- Push the gaps in the order the specification gives.

## Explanation

This is the bar most Rust teams hold: formatted, clippy-clean with warnings as errors, and tested, on every push. A reviewer bot like this is also a nice small portfolio piece, and it shows you know why each step is there.
