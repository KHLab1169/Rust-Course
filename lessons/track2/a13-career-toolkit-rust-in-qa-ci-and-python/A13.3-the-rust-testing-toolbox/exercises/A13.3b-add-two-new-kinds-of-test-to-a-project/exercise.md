# Add two new kinds of test to a project

In one of your own crates, add a proptest property test for a function that has a natural property (a round trip, an invariant, or agreement with a simpler version), and run cargo llvm-cov to find one important line no test covers. Add a test for it. If you have time, run cargo mutants and fix one surviving mutant.

## Hints

- cargo add --dev proptest, then use proptest::prelude::*; and the proptest! macro.
- cargo install cargo-llvm-cov, then cargo llvm-cov --html opens a coverage report.
- cargo install cargo-mutants, then cargo mutants lists the mutants your tests missed.

## Explanation

Each tool answers a different question: proptest asks "is there any input that breaks this rule?", coverage asks "which code did no test run?", and mutation testing asks "would my tests notice if this line were wrong?". Coverage alone can be 100% with weak assertions; mutants expose that.

## Checklist

- A proptest test runs with cargo test
- You read a coverage report and added a test for an uncovered line
- You can explain the difference between coverage and mutation testing in one sentence each
