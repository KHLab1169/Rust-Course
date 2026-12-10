# Write up a flaky test diagnosis

Two tests in one crate both write to target/tmp/config.json and pass on their own, but fail together about one run in five on CI. Write a short diagnosis: the cause, how you'd prove it, and the fix. Then name two other common causes of flaky Rust tests and the fix for each.

## Hints

- cargo test runs tests in parallel threads by default.
- cargo test -- --test-threads=1 making the failure disappear is strong evidence of shared state.
- Give each test its own temporary directory (the tempfile crate) instead of a shared path.

## Explanation

A good diagnosis has three parts: the mechanism, evidence that it's really the cause, and a fix that removes the cause rather than hiding the symptom. Forcing tests to run one at a time is a useful experiment but a poor fix.

## Checklist

- The cause names parallel tests sharing a file
- The proof is an experiment you could actually run
- The fix isolates the tests instead of serialising them
- Two other causes, each with a matching fix
