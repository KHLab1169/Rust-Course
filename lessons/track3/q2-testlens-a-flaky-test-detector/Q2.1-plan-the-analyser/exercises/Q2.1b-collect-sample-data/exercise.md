# Collect sample data

Create a tests/fixtures folder with three small JUnit XML files that together contain one flaky test, one always-failing test, one skipped test and one always-passing test. These become your integration test inputs.

## Hints

- Keep each file under 20 lines.
- Vary only the flaky test's result between files.
- Include time attributes so the slowest list can be tested.

## Explanation

Small, hand-made fixtures make integration tests readable and give you exact expected numbers. Real CI reports are great for a final smoke test but too large to reason about in assertions.

## Checklist

- Create a tests/fixtures folder with three small JUnit XML files that together contain one flaky test, one always-failing test, one skipped test and one always-passing test
- These become your integration test inputs
- You could explain each point out loud to someone else
