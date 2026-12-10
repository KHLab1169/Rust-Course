# Practice: Acronyms and safe truncation

Write acronym(phrase) and truncate_chars(s, n).

Specification:
- acronym returns the upper-case first letter of each word. Words are separated by spaces or hyphens; other punctuation is ignored.
- truncate_chars returns at most n characters (not bytes) of s; if it cut anything off, it adds "…" (one character) so the result has n + 1 characters.

Examples:
- acronym("Portable Network Graphics") returns "PNG"
- acronym("Complementary metal-oxide semiconductor") returns "CMOS"
- truncate_chars("héllo wörld", 5) returns "héllo…"

Edge cases: truncate_chars("tea", 5) returns "tea" unchanged; acronym("") returns "".

## Hints

- split accepts several separators: phrase.split([' ', '-']) gives the words one by one.
- In each word, loop over chars() and stop with break at the first c.is_alphabetic(), so a leading ( is skipped.
- c.to_uppercase() can give more than one character, so push each one. Count and take characters with chars(), not bytes: é is two bytes.

## Explanation

Rust strings are UTF-8, so byte positions and character positions differ: slicing &s[..5] could even panic in the middle of é. Working with chars() keeps both functions correct for any text.
