# Controlling how tests are run

Running tests in parallel or one at a time, showing output from passing tests, running tests by name, and ignoring slow tests.

## Idea

`cargo test` accepts options for itself and, after `--`, for the **test binary**. The most useful ones change what runs and what you see. Tests run in **parallel** threads by default, which is fast but means tests must not share state such as a file or environment variable; `cargo test -- --test-threads=1` runs them one at a time when they must.

Output from passing tests is **captured** (hidden) so the report stays readable; only failing tests show what they printed. `cargo test -- --show-output` (or `--nocapture`) shows everything, useful when debugging. To run a **subset**, pass a filter: `cargo test split` runs every test whose name contains "split", and `cargo test tests::exact_name -- --exact` runs one.

Slow tests (network, large data) can be marked **`#[ignore]`** (optionally with a reason): they are skipped by default and listed as ignored, and `cargo test -- --ignored` runs only them, `--include-ignored` runs everything. `cargo test --release` tests optimised code, and `cargo test --doc` runs only documentation examples. Exit codes follow convention: 0 when all tests pass, non-zero otherwise, which is what CI relies on.

## How

- Filter by name: `cargo test part_of_name`; exact: `cargo test path::name -- --exact`.
- One thread: `cargo test -- --test-threads=1`.
- Show prints from passing tests: `cargo test -- --show-output`.
- `#[ignore = "reason"]` to skip by default; `-- --ignored` / `--include-ignored` to run.
- `cargo test --lib`, `--doc`, `--test name` target kinds of tests.

## Common mistakes

**Tests sharing files or environment variables while running in parallel.** Use separate temp paths, or `--test-threads=1` as a last resort.

**Debugging with prints and wondering where they went.** Use `--show-output` (or `--nocapture`).

**Deleting slow tests.** Mark them `#[ignore]` and run them in a nightly CI job.

## Key points

- Filters select tests by name; `--exact` for one.
- Tests run in parallel; `--test-threads=1` serialises them.
- Output of passing tests is captured; `--show-output` shows it.
- `#[ignore]` skips slow tests by default; `--ignored` runs them.
