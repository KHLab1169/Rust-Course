# Aggregate across runs

Write fn analyse(runs: &[Vec<CaseResult>]) -> Vec<TestStats> where TestStats has id, passes, fails, avg_seconds and a Class (Stable, Flaky, Broken). Sort flaky tests first by failure rate. Test it with the three-run scenario from your fixtures.

## Hints

- Accumulate into a HashMap<String, (passes, fails, total_seconds, count)>.
- Skipped results count toward neither passes nor fails.
- Classify with Broken when passes == 0 and fails > 0, Flaky when both are positive.

## Explanation

total_cmp sorts floats without the NaN pitfalls of partial_cmp. A test that is only ever skipped ends up Stable with zero runs; consider reporting those separately, since a permanently skipped test is its own kind of risk.

## Checklist

- Write fn analyse(runs: &[Vec<CaseResult>]) -> Vec<TestStats> where TestStats has id, passes, fails, avg_seconds and a Class (Stable, Flaky, Broken)
- Sort flaky tests first by failure rate
- Test it with the three-run scenario from your fixtures
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
