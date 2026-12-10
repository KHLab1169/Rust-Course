# Line numbers

Write search_numbered(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> that returns the 1-based line number with each match, test-first, and print results as "3 line text".

## Hints

- contents.lines().enumerate() gives (index, line) pairs starting at 0.
- Add 1 to the index for human line numbers.
- Keep the same 'a on contents and the returned slices.

## Explanation

This is grep -n. Lesson 13.2 writes the same function as one iterator chain with enumerate, filter and map; compare the two then.

## Checklist

- Write search_numbered(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> that returns the 1-based line number with each match, test-first, and print results as "3 line text"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
