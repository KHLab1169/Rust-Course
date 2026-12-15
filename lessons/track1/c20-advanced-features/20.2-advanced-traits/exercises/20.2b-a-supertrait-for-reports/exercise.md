# A supertrait for reports

Define trait Report: Display + Debug with a default report method that combines both formats, and implement it for a TestRun struct.

Specification:
- trait Report: fmt::Display + fmt::Debug has a default fn report(&self) -> String that returns the Display text, a newline, then "  details: " and the Debug text.
- #[derive(Debug)] struct TestRun { passed: u32, failed: u32 } is written for you.
- Display for TestRun shows "<passed>/<total> passed (<percent>%)", with the percentage rounded to a whole number.
- impl Report for TestRun {} is enough: report comes from the default.

Examples:
- TestRun { passed: 47, failed: 3 } displays as "47/50 passed (94%)", and its report() is "47/50 passed (94%)\n  details: TestRun { passed: 47, failed: 3 }".

Edge cases: TestRun { passed: 2, failed: 1 } displays as "2/3 passed (67%)". A run always has at least one test.

## Hints

- The default method can use {self} and {self:?}, because every Report is Display and Debug.
- In Display, total = passed + failed, and the percentage is passed as f64 / total as f64 * 100.0, printed with {:.0}.
- impl Report for TestRun {} has an empty body.

## Explanation

The supertrait bound lets the default method use {self} and {self:?}, because every implementer is guaranteed to have both. Forgetting Display on TestRun gives a clear compile error pointing at the missing bound.
