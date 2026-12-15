# Count matches

Add count(query, contents) that returns how many lines contain the query, writing its test first.

Specification:
- search(query, contents) from the lesson is written for you.
- pub fn count(query: &str, contents: &str) -> usize returns the number of lines that contain query, case-sensitively.
- Write your own test in a #[cfg(test)] mod tests block before the function: it isn't graded, but it's the point of the lesson.

Examples:
- For "a cat\na dog\nanother cat", count("cat", ...) returns 2 and count("bird", ...) returns 0

Edge cases: a line with the query twice counts once; count("Cat", ...) on "a cat" is 0.

## Hints

- Write the test, watch it fail (todo!() panics), then write count.
- count is one line on top of search: search(query, contents).len().
- count doesn't return anything borrowed, so it needs no lifetime.

## Explanation

Building count on search means one place decides what a match is: if search changes, count follows. The test written first describes the behaviour before the code exists, and passes once the code is right.
