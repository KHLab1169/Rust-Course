# Test a word counter

Write word_count(s: &str) -> usize and four tests, normal text, extra spaces, an empty string and newlines, each with a custom failure message.

## Hints

- split_whitespace handles spaces, tabs and newlines.
- assert_eq!(word_count("  a  b "), 2, "extra spaces should not add words");
- Put the tests in mod tests with use super::*.

## Explanation

Testing the edge cases (empty input, odd spacing) is where most bugs hide, which you know well from QA. Each test checks one behaviour, so a failure tells you exactly what broke.

## Checklist

- Write word_count(s: &str) -> usize and four tests, normal text, extra spaces, an empty string and newlines, each with a custom failure message
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
