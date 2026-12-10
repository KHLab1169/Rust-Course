# Practice: Slices of text and numbers

Write first_sentence(text) and middle(values), both returning slices that borrow from their input.

Specification:
- first_sentence returns the text up to and including the first '.', '!' or '?', with surrounding spaces trimmed. If there is none, return the whole text trimmed.
- middle returns the slice without its first and last element; for fewer than 3 elements it returns an empty slice.

Examples:
- first_sentence("Hi there. How are you?") returns "Hi there."
- middle(&[1, 2, 3, 4]) returns &[2, 3]

Edge cases: first_sentence("  no ending ") returns "no ending"; middle(&[1, 2]) returns &[].

## Hints

- Walk the bytes like first_word in the lesson: for (i, &byte) in text.as_bytes().iter().enumerate(), and compare byte with b'.', b'!' and b'?'.
- When you find one, return text[..=i].trim(): ..= includes the character at i. After the loop, return text.trim().
- &values[1..values.len() - 1] drops the first and last element.

## Explanation

Slices are views into existing data, so these functions return without copying anything, and the borrow checker makes sure the caller keeps the original alive. The inclusive range ..= keeps the full stop.
