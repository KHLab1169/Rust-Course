# Recap: Writing automated tests

## Summary

- Tests are functions marked #[test]; cargo test builds and runs them in parallel.
- assert!, assert_eq! and assert_ne! check results; add a message for clearer failures.
- should_panic with expected tests panics precisely; tests can also return Result.
- Arguments after -- control the test runner, such as --test-threads=1, --show-output and --ignored.
- Unit tests sit in a cfg(test) module next to the code; integration tests live in tests/ and use only the public API.

## Functions

| Call | What it does |
| --- | --- |
| #[test] | Mark a function as a test. |
| assert_eq!(left, right, "msg") | Check equality, printing both values on failure. |
| #[should_panic(expected = "text")] | Pass only if the code panics with that text. |
| #[ignore = "reason"] | Skip a test unless asked for. |
| #[cfg(test)] mod tests { use super::*; } | Unit tests that can see private items. |
| tests/name.rs | An integration test crate. |
| cargo test name -- --exact | Run one test by its full name. |

## Next

Chapter 12 uses everything so far to build a real command-line tool, a small version of grep.
