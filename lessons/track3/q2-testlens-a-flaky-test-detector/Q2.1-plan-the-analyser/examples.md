# Examples for Q2.1

## Worked example: The JUnit XML shape and the model

The definition of flaky is a product decision, so write it down and test it. Using classname::name as the identity lets results from many report files line up. Skipped results are ignored for flakiness.

## Example 1: Classifying a test from its history

The same "it has both passes and failures" observation splits into two very different findings: `wrong_password` flips back and forth (flaky, 66% pass rate, four flips), while `apply_coupon` passed and then failed consistently from run 4 onward (a regression to investigate, not to retry). Skipped runs don't count, so the SSO test and the two-run new test don't have enough data to be judged.

## Example 2: Stable ids across runs

Test names alone collide (two suites can both have `test_valid_password`), so the id combines class and name, and normalises the retry suffix some runners add so a retried test is still recognised as the same test. Getting identity right is what makes cross-run statistics meaningful.
