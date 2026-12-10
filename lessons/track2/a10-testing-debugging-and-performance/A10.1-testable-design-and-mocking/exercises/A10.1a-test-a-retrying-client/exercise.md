# Test a retrying client

Write trait Transport { fn get(&self, url: &str) -> Result<String, String>; } and fetch_with_retry(t: &impl Transport, url: &str, attempts: u32). Test it with a fake transport that fails a set number of times before succeeding, and assert how many calls were made.

## Hints

- The fake holds a Cell<u32> counting calls and a failures_before_success number.
- Return Err while calls <= failures, then Ok.
- Write tests for success after retries and for giving up.

## Explanation

Cell is enough for a counter behind &self in single-threaded tests. Asserting the number of calls verifies the retry policy itself, not just the final result, which is the kind of check that catches subtle regressions.

## Checklist

- Write trait Transport { fn get(&self, url: &str) -> Result<String, String>; } and fetch_with_retry(t: &impl Transport, url: &str, attempts: u32)
- Test it with a fake transport that fails a set number of times before succeeding, and assert how many calls were made
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
