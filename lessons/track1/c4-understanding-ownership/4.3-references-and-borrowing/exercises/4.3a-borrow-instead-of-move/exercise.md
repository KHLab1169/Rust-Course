# Borrow instead of move

Rewrite calculate_length from the last lesson so it borrows the String and returns just the length; the caller keeps the string.

Specification:
- calculate_length takes a &String and returns its length in bytes as a usize.
- The caller still owns the String afterwards, so it can keep using it.

Examples:
- With let s = String::from("borrowing");, calculate_length(&s) returns 9, and s is still "borrowing" afterwards.

Edge cases: an empty String has length 0, and spaces count: "  padded  " is 10.

## Hints

- Change the parameter type to &String.
- Call it with calculate_length(&s).
- Later, idiomatic Rust takes &str instead; you will see why in the slices lesson.

## Explanation

The function borrows the String, reads it and gives it back automatically when it returns. No ownership changes hands, so there is nothing to return but the answer. The style notes suggest &str for the parameter: that's the slices lesson, coming next.
