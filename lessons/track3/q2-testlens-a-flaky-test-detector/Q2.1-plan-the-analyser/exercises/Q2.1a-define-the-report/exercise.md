# Define the report

Write the output you want testlens to print for a folder of 20 CI reports, including overall pass rate, the flaky tests sorted by failure rate, consistently failing tests, and the five slowest tests by average time.

## Hints

- Separate flaky (sometimes fails) from broken (always fails); they need different actions.
- Show counts as well as rates, so 1 of 2 is not mistaken for 10 of 20.
- Keep it scannable, one line per test.

## Explanation

Splitting flaky from broken is the most valuable part, since flaky tests erode trust in CI while broken tests block it. This is exactly the triage a QA lead does by hand today.

## Checklist

- Write the output you want testlens to print for a folder of 20 CI reports, including overall pass rate, the flaky tests sorted by failure rate, consistently failing tests, and the five slowest tests by average time
- You could explain each point out loud to someone else
