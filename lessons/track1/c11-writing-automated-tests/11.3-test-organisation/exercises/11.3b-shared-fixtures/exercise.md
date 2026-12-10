# Shared fixtures

Add tests/common/mod.rs with a function sample_text() -> &'static str, and use it from two different integration test files.

## Hints

- Each file in tests/ that uses it needs mod common; at the top.
- Use the folder form common/mod.rs so cargo does not run it as its own test crate.
- Mark the helper pub.

## Explanation

If you wrote tests/common.rs instead, cargo test would list it as a test file with zero tests, which is noisy and confusing. The mod.rs form avoids that.

## Checklist

- Add tests/common/mod.rs with a function sample_text() -> &'static str, and use it from two different integration test files
- You could explain each point out loud to someone else
