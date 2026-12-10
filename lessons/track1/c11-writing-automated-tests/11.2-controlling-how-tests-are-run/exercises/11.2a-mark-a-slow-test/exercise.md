# Mark a slow test

Add a test that sleeps for three seconds and mark it #[ignore = "slow"]. Run cargo test, then cargo test -- --ignored, and note the counts in the summary line.

## Hints

- std::thread::sleep(std::time::Duration::from_secs(3));
- The ignore attribute can carry a reason in quotes.
- The summary line shows passed, failed and ignored counts.

## Explanation

Ignoring slow tests keeps the normal test run fast enough to use all the time, while CI can still run everything with --include-ignored.

## Checklist

- Add a test that sleeps for three seconds and mark it #[ignore = "slow"]
- Run cargo test
- Cargo test -- --ignored, and note the counts in the summary line
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
