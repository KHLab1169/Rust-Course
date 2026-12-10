# Tests that catch real bugs

Write the tests for shipping_cost. The grader runs them against the correct function and against five versions with a planted bug, like a mutation-testing tool (cargo-mutants) would. Your tests must pass on the correct code and fail on every mutant.

Specification of shipping_cost(weight_g: u32, express: bool, order_cents: u32) -> u32:
- 500 cents for parcels up to and including 1000 g.
- Above that, add 200 for every started 500 g: 1001 g to 1500 g costs 700, 1501 g costs 900.
- Express doubles the price.
- Orders of 10000 cents or more ship free, unless they're express.

What to write:
- A #[cfg(test)] mod tests block with use super::*; and #[test] functions.
- Don't write shipping_cost: the grader supplies it.

Tip: choose values right at each boundary (1000 and 1001 g, 9999 and 10000 cents), and an express price where doubling and adding 500 disagree.

## Hints

- Every rule in the specification needs a test whose input sits exactly where the rule changes the answer.
- For 1 kg, doubling 500 and adding 500 both give 1000, so an express test at 1 kg can't tell them apart.
- Test the combination express plus a large order, or the reordering bug survives.

## Explanation

A test suite's strength is measured by the bugs it catches, not by how many tests it has. cargo-mutants automates exactly this on a real crate: it changes your code and reports every mutant your tests didn't notice, which is a strong talking point in a QA interview.
