# Balanced brackets

Write is_balanced(s), which checks that (), [] and {} are properly nested, ignoring every other character.

Specification:
- fn is_balanced(s: &str) -> bool returns true when every opening bracket has a matching closing bracket of the same kind, closed in the right order.
- Characters other than ( ) [ ] { } are ignored.

Examples:
- is_balanced("([]{})") is true; is_balanced("(]") and is_balanced("((") are false.

Edge cases: a string with no brackets, including "", is balanced. "([)]" is not: the brackets overlap instead of nesting. ")(" is not either.

## Hints

- Use a Vec<char> as a stack.
- Push opening brackets; on a closing bracket, pop and check it matches.
- The string is balanced only if the stack is empty at the end.

## Explanation

A Vec is Rust's stack, push and pop at the end are O(1). Comparing stack.pop() with Some(expected) handles both the mismatch and the empty-stack cases in one test.
