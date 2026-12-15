# Convert your error to thiserror

Rewrite the TransferError from A4.1 with thiserror attributes, keeping the same messages and tests.

## Hints

- #[error("need {needed}, have {available}")] works with named fields.
- #[error("no account {0}")] refers to the first tuple field.
- Remove the manual Display and Error impls.

## Explanation

Thirty lines of boilerplate become attributes, and the behaviour is identical. thiserror adds nothing to your public API; callers just see a normal error enum.

## Checklist

- Rewrite the TransferError from A4.1 with thiserror attributes, keeping the same messages and tests
- The manual Display and Error impls are gone, and the A4.1 tests pass unchanged
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
