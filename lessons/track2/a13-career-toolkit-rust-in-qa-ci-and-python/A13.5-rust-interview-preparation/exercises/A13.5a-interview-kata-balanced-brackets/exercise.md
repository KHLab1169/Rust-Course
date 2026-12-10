# Interview kata: balanced brackets

A classic live-coding question. Write is_balanced(s) and first_error(s).

Specification:
- Brackets are (), [] and {}; all other characters are ignored.
- is_balanced returns true when every opening bracket is closed by the matching kind, in the right order.
- first_error returns None for balanced text, otherwise Some(index) of the first problem: the character index of a closing bracket that doesn't match (or has nothing to close), or s.chars().count() if some brackets are left open at the end.

Examples:
- is_balanced("fn main() { let v = [1, 2]; }") is true
- first_error("(]") is Some(1)
- first_error("((") is Some(2)

Edge cases: an empty string is balanced; ")(" fails at index 0.

## Hints

- A stack of open brackets: push on an opener, pop and compare on a closer.
- stack.pop() != Some(expected) handles both the wrong kind and an empty stack.
- Anything still on the stack at the end is an unclosed bracket.

## Explanation

Interviewers use this to see whether you reach for the right data structure and handle the edge cases (empty input, closing first, leftovers) without prompting. Writing is_balanced on top of first_error avoids duplicating the logic. Say your test cases out loud before coding: it's the QA habit that sets you apart.
