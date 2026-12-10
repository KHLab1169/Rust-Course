# Length and the string back

Write calculate_length(s: String) -> (String, usize) that returns the string and its length, so the caller can keep using the string.

## Hints

- s.len() gives the length in bytes.
- Compute the length before you move s into the tuple.
- In main, destructure with let (s, len) = calculate_length(s);

## Explanation

This works, but notice how awkward it is to thread the String back out. In the next lesson the same function becomes fn calculate_length(s: &String) -> usize.

## Checklist

- Write calculate_length(s: String) -> (String, usize) that returns the string and its length, so the caller can keep using the string
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
