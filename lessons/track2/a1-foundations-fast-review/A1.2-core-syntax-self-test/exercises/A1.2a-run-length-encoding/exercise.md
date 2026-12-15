# Run-length encoding

Write rle(s), which run-length encodes a string: each run of the same character becomes the character followed by the length of the run.

Specification:
- fn rle(s: &str) -> String returns, for each run of equal characters in order, the character and then its count.
- The count is always written, even when it is 1, and can have more than one digit.
- Include your own tests for an empty string and a single character: they aren't graded.

Examples:
- rle("aaabccdddd") is "a3b1c2d4".

Edge cases: rle("") is "" and rle("z") is "z1". Twelve a's give "a12". Runs are of characters, not bytes: rle("ééé") is "é3".

## Hints

- Walk the chars while tracking the current char and its count.
- When the char changes, push the previous one and its count to the output.
- Don't forget to push the last run after the loop, or use chars().peekable() to look ahead instead.

## Explanation

peekable lets you look at the next item without consuming it, which removes the "remember to push the last run" bookkeeping entirely.
