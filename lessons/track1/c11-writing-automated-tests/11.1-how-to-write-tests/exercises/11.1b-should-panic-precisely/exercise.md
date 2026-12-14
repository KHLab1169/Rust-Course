# Should panic, precisely

This time you write the tests. The grader supplies Grade and runs your tests against it and against four versions with a planted bug. Your tests must pass on the correct code and fail on every buggy one.

Specification of Grade::new(score: u8) -> Grade:
- A score over 100 panics with a message that starts "score above 100".
- A score of 0 panics with the message "score is zero".
- Any other score, 1 to 100, makes a Grade, and value() returns it.

What to write:
- A #[cfg(test)] mod tests block with use super::*;.
- Two #[should_panic(expected = "...")] tests, one for each panic, each checking the right message.
- One ordinary test that a valid score works: use the highest valid score.
- Don't write Grade itself: the grader supplies it.

Examples: Grade::new(101) panics with "score above 100: 101"; Grade::new(0) panics with "score is zero"; Grade::new(100).value() is 100.

## Hints

- #[should_panic] on its own passes for any panic, even the wrong one: add expected = "score is zero" so the message has to match.
- expected only needs part of the message, so "score above 100" matches "score above 100: 101".
- Testing the boundary, 100, catches code that uses >= where it should use >.

## Explanation

A should_panic test without expected passes as long as something panics, so a bug that panics for the wrong reason slips through. Checking the message pins down which check fired. Boundary values like 100 are where off-by-one bugs live.
