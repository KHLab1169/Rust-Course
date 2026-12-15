# Aggregate across runs

Write analyse, which turns several runs of test results into one TestStats per test, classifies each as Stable, Flaky or Broken, and sorts flaky tests first by failure rate. Test it with the three-run scenario from your fixtures.

Specification:
- Verdict, CaseResult { id, verdict, seconds }, Class, TestStats { id, passes, fails, avg_seconds, class } and TestStats::fail_rate are written for you.
- pub fn analyse(runs: &[Vec<CaseResult>]) -> Vec<TestStats> returns one entry per test id seen in any run.
- passes and fails count Passed and Failed results; Skipped results count toward neither, and aren't in avg_seconds either. avg_seconds is the mean of the counted results' seconds, or 0.0 if there are none.
- class is Broken when a test never passed but failed at least once, Flaky when it both passed and failed, and Stable otherwise.
- The result is sorted Flaky first, then Broken, then Stable; within a class, by failure rate from highest to lowest, then by id.

Examples:
- Over three runs where cart::coupon fails, passes, fails, cart::refund always fails and cart::add always passes, the result starts with cart::coupon (Flaky, 1 pass, 2 fails), then cart::refund (Broken), then cart::add (Stable).

Edge cases: a test that is only ever skipped is Stable with no passes, no fails and avg_seconds 0.0.

## Hints

- Accumulate into a HashMap<&str, (passes, fails, total_seconds, count)>.
- Skipped results count toward neither passes nor fails: continue past them.
- sort_by with a rank for each class, then b.fail_rate().total_cmp(&a.fail_rate()), then the id.

## Explanation

total_cmp sorts floats without the NaN pitfalls of partial_cmp. A test that is only ever skipped ends up Stable with zero runs; consider reporting those separately, since a permanently skipped test is its own kind of risk.
