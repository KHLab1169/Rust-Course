# Balanced brackets

Write is_balanced(s: &str) -> bool that checks (), [] and {} are properly nested, ignoring other characters.

## Hints

- Use a Vec<char> as a stack.
- Push opening brackets; on a closing bracket, pop and check it matches.
- The string is balanced only if the stack is empty at the end.

## Explanation

A Vec is Rust's stack, push and pop at the end are O(1). Comparing stack.pop() with Some(expected) handles both the mismatch and the empty-stack cases in one test.

## Checklist

- Write is_balanced(s: &str) -> bool that checks (), [] and {} are properly nested, ignoring other characters
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
