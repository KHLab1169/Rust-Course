# Practice: Constants and shadowing

Write to_seconds(hours, minutes, seconds) using constants, and trimmed_len(text) using shadowing.

Specification:
- Define const SECONDS_PER_MINUTE: u32 = 60 and const SECONDS_PER_HOUR: u32 = 3600 and use them.
- to_seconds returns the total number of seconds as a u32.
- trimmed_len returns how many bytes are left after removing the spaces around text: first shadow text with its trimmed version (let text = text.trim();), then return text.len().

Examples:
- to_seconds(1, 2, 3) returns 3723
- trimmed_len("  a b  c ") returns 6

Edge cases: to_seconds(0, 0, 0) is 0; text that is only spaces gives 0.

## Hints

- Constants are written in capitals and need a type: const SECONDS_PER_HOUR: u32 = 3600;
- let text = text.trim(); makes a new text that hides the old one: that is shadowing.
- After shadowing, text.len() counts the bytes of the trimmed text.

## Explanation

Named constants explain the numbers and can't be changed by accident. Shadowing reuses a name for a transformed value without needing mut, and the old, untrimmed text can no longer be used by mistake.
