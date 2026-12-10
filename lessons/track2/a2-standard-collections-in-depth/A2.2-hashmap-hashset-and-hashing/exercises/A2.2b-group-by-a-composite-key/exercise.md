# Group by a composite key

Given test results as (suite, platform, passed: bool), build a HashMap<(String, String), (u32, u32)> of pass and fail counts per suite and platform, and print the failing combinations.

## Hints

- A tuple of Strings is hashable, so it can be a key directly.
- entry(key).or_insert((0, 0)) gives a mutable (pass, fail) pair.
- Filter entries where the fail count is above zero.

## Explanation

Tuples, and any struct deriving Hash and Eq, make natural composite keys. This is a small version of the flaky-test dashboards QA teams build.

## Checklist

- Given test results as (suite, platform, passed: bool), build a HashMap<(String, String), (u32, u32)> of pass and fail counts per suite and platform, and print the failing combinations
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
