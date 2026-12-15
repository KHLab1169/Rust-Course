# Group by a composite key

Given test results as (suite, platform, passed), count passes and failures per suite and platform with a composite HashMap key, and list the combinations that failed.

Specification:
- fn tally(results: &[(&str, &str, bool)]) -> HashMap<(String, String), (u32, u32)> maps each (suite, platform) to its (passed, failed) counts.
- fn failing(results: &[(&str, &str, bool)]) -> Vec<((String, String), (u32, u32))> returns the entries with at least one failure, sorted by suite and then platform.
- main prints each failing combination.

Examples:
- For [("login", "ios", true), ("login", "android", false), ("login", "ios", true), ("pay", "web", false)], tally gives ("login", "ios") the counts (2, 0), and failing returns the entries for (login, android) and (pay, web), in that order.

Edge cases: the same suite on two platforms is two separate entries. No results give an empty map and an empty list.

## Hints

- A tuple of Strings is hashable, so it can be a key directly.
- entry(key).or_insert((0, 0)) gives a mutable (pass, fail) pair.
- In failing, keep the entries whose fail count is above zero, then sort.

## Explanation

Tuples, and any struct deriving Hash and Eq, make natural composite keys. This is a small version of the flaky-test dashboards QA teams build.
