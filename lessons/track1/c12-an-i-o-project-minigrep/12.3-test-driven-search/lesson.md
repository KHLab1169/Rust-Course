# Test-driven search

Write a failing test first, then a search function that returns matching lines, and see why it needs a lifetime annotation.

## Idea

The search logic is developed **test first**. Write a test describing the behaviour (given this query and these contents, the result is exactly these lines), watch it fail, then write just enough code to make it pass. The test pins down details before you write them: does "duct" match "productive"? (Yes: it is a substring search.)

The function signature needs an explicit **lifetime**: `pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>`. The returned lines are slices of `contents`, not of `query`, and the annotation tells the compiler exactly that: the results live as long as `contents`. Without it, the compiler cannot tell which input the returned references borrow from and asks for the annotation. Returning slices instead of new Strings avoids copying every matching line.

The implementation is a loop: for each line in `contents.lines()`, if `line.contains(query)`, push it onto a result vector. Once the test passes, `run` calls `search` and prints each result. Because `search` takes text, not a file name, it is easy to test with string literals, a design that falls out naturally when tests come first.

## How

- Write the test first: query, contents, expected `Vec<&str>`; see it fail.
- `fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str>`.
- Loop over `contents.lines()`, keep lines that `contains(query)`.
- Test pure functions on strings; keep file I/O in `run`.
- Re-run the tests after every change.

## Common mistakes

**Writing the code before the test.** The test is what pins down edge cases like substrings and case.

**Returning `Vec<String>`.** It copies every line; slices of `contents` are free.

**Testing through files.** Test the pure function with string literals; test I/O separately.

## Key points

- Write a failing test first, then the minimum code to pass.
- The lifetime ties returned slices to `contents`.
- Pure functions on strings are easy to test.
- Tests document details such as substring and case behaviour.
