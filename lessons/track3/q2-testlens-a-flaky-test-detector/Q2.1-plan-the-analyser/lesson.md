# Plan the analyser

Understand the JUnit XML format, define what "flaky" means for this tool, and model test cases, runs and verdicts as types.

## Idea

**testlens** analyses JUnit XML reports from many CI runs to find tests that can't be trusted. JUnit XML is the de facto interchange format: pytest, Jest, Maven, Gradle, Go and cargo-nextest can all emit it. A report contains `<testsuite>` elements holding `<testcase classname=".." name=".." time="..">`, where a child `<failure>` or `<error>` means it failed and `<skipped/>` means it was skipped; no child means it passed.

The analysis needs a precise definition of **flaky**: a test that both passed and failed **on the same code**. That rules out tests that started failing because of a real change, which is a regression, not a flake. In practice, comparing runs of the same commit is ideal; with mixed commits, looking at the **pattern** helps: `P P F P F P` (many flips) suggests flakiness, `P P P F F F` (one flip, then consistent failure) suggests a regression. Require a **minimum number of runs** before judging, so one failure on a brand-new test isn't labelled.

Model it with types: a `Verdict` enum, a `CaseResult` with a stable id (`classname::name`), and a `Classification` enum (`Stable`, `Flaky`, `Broken`, `Regressed`, `NotEnoughData`) that the report and the exit code both use.

## How

- Parse `testcase` elements; failure or error child = failed, skipped child = skipped.
- Id each test by `classname::name` so it matches across runs.
- Flaky = passed and failed on the same code; count flips to spot regressions.
- Require a minimum number of non-skipped runs before classifying.
- One `Classification` enum drives the report and the exit code.

## Common mistakes

**Calling every intermittent failure "flaky".** A consistent failure after a change is a regression.

**Judging tests with very few runs.** Require a minimum before classifying.

**Using the test name alone as an id.** Names repeat across suites; include the class.

## Key points

- JUnit XML is the common format for test results.
- Flaky means passed and failed on the same code; flips reveal the pattern.
- Stable ids make results comparable across runs.
- One Classification enum drives every output.
