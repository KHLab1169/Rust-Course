# Count matches

Add pub fn count<'a>(query: &str, contents: &'a str) -> usize and a test for it, writing the test before the function.

## Hints

- Write the test first and watch it fail to compile, then add the function.
- You can reuse search and call .len() on the result.
- Or count directly: loop over contents.lines() and add 1 for each line that contains query.

## Explanation

count returns a number, not a reference, so it needs no lifetime at all. Test-driven development makes you decide what the function should return before you think about how.

## Checklist

- Add pub fn count<'a>(query: &str, contents: &'a str) -> usize and a test for it, writing the test before the function
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
