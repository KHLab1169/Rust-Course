# Practice: Tests that catch bugs (leap years)

This time you write the tests. The grader runs them against the correct is_leap_year and against four versions with a planted bug. Your tests must pass on the correct code and fail on every buggy one.

Specification of is_leap_year(year: u32) -> bool:
- A year divisible by 4 is a leap year,
- except a year divisible by 100, which is not,
- except a year divisible by 400, which is.

What to write:
- A #[cfg(test)] mod tests block with use super::*; and #[test] functions.
- Don't write is_leap_year itself: the grader supplies it.

Examples: 2024 is a leap year, 2023 is not, 1900 is not, 2000 is.

## Hints

- Each rule in the specification needs a test with a year where that rule decides the answer.
- 1900 is divisible by 4 and by 100 but not by 400; 2000 is divisible by all three.
- Don't forget a plain common year, or code that always says true would pass.

## Explanation

This is mutation testing in miniature: a test suite is only as good as the bugs it catches. Picking inputs where a correct and a plausibly wrong version disagree (1900, 2000) is the skill; checking only 2024 and 2023 leaves two of the four bugs alive.
