# Practice: A version banner

Write version_banner(major, minor, patch) that returns the text Rust prints for a version, such as "Rust 1.85.0".

Specification:
- The parameters are u32 values.
- Return a String in the form Rust MAJOR.MINOR.PATCH.

Examples:
- version_banner(1, 85, 0) returns "Rust 1.85.0"
- version_banner(2, 0, 13) returns "Rust 2.0.13"

Edge cases: zeros are printed as 0, so version_banner(0, 0, 0) is "Rust 0.0.0".

## Hints

- format! takes the same text and {} placeholders as println! (lesson 1.2), but gives the text back as a String instead of printing it.
- Variables can go straight inside the braces: {major}.
- The function body is one expression, with no semicolon at the end.

## Explanation

format! builds the text and, because it is the last expression without a semicolon, it becomes the return value. The tests compare the whole string, so the order and the capital R matter.
