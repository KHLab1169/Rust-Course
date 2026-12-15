# Test a retrying client

Write fetch_with_retry, which calls a Transport until it succeeds or the attempts run out. Test it with a fake transport that fails a set number of times, and check how many calls were made.

Specification:
- pub trait Transport { fn get(&self, url: &str) -> Result<String, String>; } is written for you.
- pub fn fetch_with_retry(t: &impl Transport, url: &str, attempts: u32) -> Result<String, String> calls t.get(url) at most attempts times, stopping at the first Ok and returning it.
- If every attempt fails, it returns the last error. With attempts = 0 it makes no calls and returns Err("no attempts made").
- Write your own tests with a fake Transport that counts its calls in a Cell<u32>: they aren't graded.

Examples:
- With a fake that fails twice, then returns Ok("body"), fetch_with_retry(&t, "u", 5) is Ok("body") after exactly 3 calls.

Edge cases: with a fake that always fails, fetch_with_retry(&t, "u", 3) makes exactly 3 calls and returns the third error.

## Hints

- The fake holds a Cell<u32> counting calls and a failures number.
- Return Err while calls <= failures, then Ok.
- Write tests for success after retries and for giving up.

## Explanation

Cell is enough for a counter behind &self in single-threaded tests. Asserting the number of calls verifies the retry policy itself, not just the final result, which is the kind of check that catches subtle regressions.
