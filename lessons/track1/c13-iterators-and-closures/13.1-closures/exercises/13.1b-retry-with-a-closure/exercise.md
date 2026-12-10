# Retry with a closure

Write retry<T, E>(times: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E> that calls op until it succeeds or the attempts run out. Test it with a closure that fails twice before succeeding.

## Hints

- Loop for attempt in 1..=times, return Ok(v) as soon as op() succeeds.
- Keep the last error and return it at the end.
- In the test, capture a mutable counter in the closure to fail the first two calls.

## Explanation

The closure needs FnMut because it changes calls. This retry helper is the core of flaky-network handling in real tools; production versions add a delay between attempts.

## Checklist

- Write retry<T, E>(times: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E> that calls op until it succeeds or the attempts run out
- Test it with a closure that fails twice before succeeding
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
