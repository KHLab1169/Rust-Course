# Borrow instead of move

Rewrite calculate_length from the last lesson so it takes &String and returns just the length. Show that the caller can still use the string afterwards.

## Hints

- Change the parameter type to &String.
- Call it with calculate_length(&s).
- Later, idiomatic Rust takes &str instead; you will see why in the slices lesson.

## Explanation

The function borrows the String, reads it and gives it back automatically when it returns. No ownership changes hands, so there is nothing to return.

## Checklist

- Rewrite calculate_length from the last lesson so it takes &String and returns just the length
- Show that the caller can still use the string afterwards
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
