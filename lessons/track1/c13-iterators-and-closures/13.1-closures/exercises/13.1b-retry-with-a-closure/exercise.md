# Retry with a closure

Write retry(times, op) that calls op until it succeeds or the attempts run out, and test it with a closure that fails twice before succeeding.

Specification:
- fn retry<T, E>(times: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E>
- It calls op at most times times, and stops as soon as op returns Ok, returning that Ok.
- If every attempt fails, it returns the last error.
- times is at least 1.
- Write your own test in a #[cfg(test)] mod tests block, with a closure that fails twice before succeeding: it isn't graded.

Examples:
- With a closure that fails on its first two calls, retry(5, ...) returns its Ok after exactly 3 calls.
- With a closure that returns Err(n) on its nth call, retry(3, ...) returns Err(3).

Edge cases: retry(1, ...) calls op once and returns whatever it returned.

## Hints

- Call op() once, then call it again up to times - 1 more times while the result is an error.
- Or loop for _ in 0..times, return straight away on Ok, and remember the last Err.
- In your test, a mut counter captured by the closure decides when it succeeds.

## Explanation

The closure needs FnMut because it changes calls. This retry helper is the core of flaky-network handling in real tools; production versions add a delay between attempts.
