# A test-table macro

Write a macro test_cases! that turns lines like add_small: (1, 2) => 3 into separate #[test] functions calling add, so each case shows up by name in cargo test.

Specification:
- pub fn add(a: i32, b: i32) -> i32 is written for you.
- test_cases! { name: (a, b) => expected, ... } expands to one #[test] fn name() for each line, which asserts that add(a, b) equals expected.
- A trailing comma after the last line is allowed.
- Use it inside mod tests with at least three cases of your own: they run, but aren't graded.

Examples:
- test_cases! { add_small: (1, 2) => 3 } makes a test add_small that passes, and test_cases! { wrong: (1, 1) => 3 } makes one that fails.

Edge cases: any expressions work as the inputs, such as (-5, 2) => -3.

## Hints

- Match $($name:ident: ($a:expr, $b:expr) => $expected:expr),* $(,)?
- Each repetition expands to a #[test] fn $name() { assert_eq!(add($a, $b), $expected); }
- Invoke the macro inside mod tests.

## Explanation

Each case becomes its own named test, so a failure report says exactly which input broke. Crates such as rstest and test-case offer this as attribute macros.
