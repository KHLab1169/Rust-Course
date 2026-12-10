# Run-length encoding

Write rle(s: &str) -> String that turns "aaabccdddd" into "a3b1c2d4". Include tests for an empty string and a single character.

## Hints

- Walk the chars while tracking the current char and its count.
- When the char changes, push the previous one and its count to the output.
- Do not forget to push the last run after the loop.

## Explanation

peekable lets you look at the next item without consuming it, which removes the "remember to push the last run" bookkeeping entirely.

## Checklist

- Write rle(s: &str) -> String that turns "aaabccdddd" into "a3b1c2d4"
- Include tests for an empty string and a single character
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
