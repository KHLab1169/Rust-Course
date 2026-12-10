# Recap: Career toolkit: Rust in QA, CI and Python

## Summary

- A recognisable Rust CI runs fmt --check, clippy with -D warnings and tests on several platforms, with caching, and its checks are required before merging.
- PyO3 and maturin put fast Rust behind a Python API: keep logic in plain Rust and let a thin #[pyfunction] convert types and errors.
- Different tools answer different questions: proptest finds breaking inputs, coverage finds untested code, mutation testing finds weak assertions.
- Flaky Rust tests usually share files, environment variables or ports between parallel tests, or depend on real time and randomness; isolate and inject instead of serialising.
- In interviews, explain the rule behind a fix, state test cases before coding, and tell STAR stories with measurable results.

## Functions

| Call | What it does |
| --- | --- |
| cargo clippy --all-targets -- -D warnings | Lint and fail on any warning. |
| cargo fmt --all --check | Fail if code isn't formatted. |
| #[pyfunction] / #[pymodule] | Expose Rust functions to Python with PyO3. |
| maturin develop --release | Build and install the extension into the current virtual environment. |
| proptest! { fn p(x in strategy) } | A property-based test. |
| cargo llvm-cov --html | A line coverage report. |
| cargo mutants | Find mutants your tests miss. |
| cargo nextest run --retries 2 | Run tests and flag ones that only pass on retry. |

## Next

Take these into the Track 3 projects: each should ship with this CI, and testlens is a natural place for the flaky-test detector and a Python binding.
