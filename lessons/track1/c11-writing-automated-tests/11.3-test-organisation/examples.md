# Examples for 11.3

## Worked example: Unit and integration tests

Unit tests live inside the crate, so they can test private functions. Integration tests sit in tests/, are compiled as separate crates and can only use your public API, exactly like a real user. Code in tests/common/mod.rs is shared but not treated as a test file.

## Example 1: Unit tests can reach private helpers

The test module is a child of `pricing`, so `use super::*` brings in the private `tax` function, and its rounding rules can be tested directly. An integration test in `tests/` could only call `total_with_tax`, because `tax` is not public.

## Example 2: An integration test in tests/, with shared setup

The integration test is its own crate: it imports the library by its package name and can only use public items. Shared setup lives in `tests/common/mod.rs`, so Cargo does not mistake it for a test file, and `--test checkout` runs just this one file.
