# Line numbers

Write search_numbered(query, contents) that returns each matching line with its line number, counting from 1, test-first.

Specification:
- pub fn search_numbered<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)>.
- Each match is (line number, line), in order; the first line of contents is line 1.
- main is written for you and prints the results as "3 line text".
- Write your own test first in a #[cfg(test)] mod tests block; it isn't graded.

Examples:
- search_numbered("two", "one\ntwo\nthree two") returns vec![(2, "two"), (3, "three two")]

Edge cases: no matches give an empty Vec; the numbers are line numbers, not match numbers, so they can skip.

## Hints

- contents.lines().enumerate() gives (index, line), with the index starting at 0.
- Push (i + 1, line) for every line that contains the query.
- The 'a says the lines borrow from contents, as in search.

## Explanation

enumerate counts from 0, as indexes do; people count lines from 1, so the + 1 converts between the two. Enumerating before filtering is what keeps the real line numbers: numbering the matches afterwards would give 1, 2, 3 whatever lines they came from.
