# Examples for Q2.2

## Worked example: Parsing a report with roxmltree

descendants() finds testcase elements whether they sit under testsuites, testsuite or nested suites, which covers the variations different test runners produce. Missing attributes fall back to sensible defaults instead of failing the whole report.

## Example 1: Aggregating several CI runs into per-test statistics

Run 3 was truncated (its `testsuite` never closes), so roxmltree reported why parsing failed and the tool skipped that run instead of giving up. The remaining runs aggregated into per-test histories: `login::retry` failed once out of three, a flaky candidate, and is also the slow one. The comma in `0,25` was normalised, and a missing `time` defaulted to zero.

## Example 2: Parser tests for real-world variations

Each test captures a variation seen in real CI artefacts: `<error>` instead of `<failure>`, suites nested inside suites with `<system-out>` noise, skipped tests next to passing ones, and truncated files. Because the parser is a pure function of a string, these tests need no files on disk.
