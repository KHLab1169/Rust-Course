# List the test cases

Write the list of test cases you will need, grouped into statistics, scheduling and CLI parsing, with at least four cases per group, including edge cases.

## Hints

- Think about zero requests, all errors, a single request, and identical latencies.
- For scheduling, what proves the concurrency limit is respected?
- For the CLI, cover defaults, invalid numbers and a missing URL.

## Explanation

Writing the test list first is classic QA practice, and in Rust each line becomes a #[test] quickly. It also exposes design questions early, such as how to report percentiles when every request failed.

## Checklist

- Write the list of test cases you will need, grouped into statistics, scheduling and CLI parsing, with at least four cases per group, including edge cases
- You could explain each point out loud to someone else
