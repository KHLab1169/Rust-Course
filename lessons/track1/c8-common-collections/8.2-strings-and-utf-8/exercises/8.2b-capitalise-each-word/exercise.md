# Capitalise each word

Write title_case(s: &str) -> String that capitalises the first letter of every word and lowercases the rest, so "hELLO wORLD" becomes "Hello World".

## Hints

- Split with s.split_whitespace() and handle each word, adding a space before every word except the first.
- Inside a word, loop over chars() with a first flag: upper-case the first character, lower-case the rest.
- to_uppercase() and to_lowercase() on a char can give more than one character, so push each one with a small for loop.

## Explanation

to_uppercase returns an iterator because some characters become several when uppercased (ß becomes SS). The first flag decides which characters are uppercased and which are lowercased.

## Checklist

- Write title_case(s: &str) -> String that capitalises the first letter of every word and lowercases the rest, so "hELLO wORLD" becomes "Hello World"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
