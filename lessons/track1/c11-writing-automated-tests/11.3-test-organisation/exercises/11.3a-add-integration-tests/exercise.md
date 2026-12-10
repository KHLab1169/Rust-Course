# Add integration tests

Turn your word counter into a library crate called textstats with pub fn word_count and pub fn char_count, then add tests/api.rs with integration tests for both.

## Hints

- cargo new textstats --lib creates src/lib.rs.
- In tests/api.rs, start with use textstats::{word_count, char_count};
- cargo test runs unit tests, integration tests and doc tests in separate sections.

## Explanation

Integration tests catch problems with your public API, such as something you forgot to make pub. They are the Rust equivalent of the end-to-end checks you would write as a QA lead, while unit tests check the internals.

## Checklist

- Turn your word counter into a library crate called textstats with pub fn word_count and pub fn char_count
- Add tests/api.rs with integration tests for both
- You could explain each point out loud to someone else
