# Fetch three pages at once

Simulate fetching three URLs with different delays using an async fn, run them together with tokio::join!, and show the total time is the longest delay rather than the sum.

## Hints

- async fn fake_fetch(url: &str, ms: u64) -> usize returns a pretend page length.
- tokio::join!(a, b, c) returns a tuple of the three results.
- Measure with Instant::now() before and elapsed() after.

## Explanation

All three waits overlap on a single thread. This is where async shines, I/O-bound work such as HTTP requests, where a thread per request would waste memory.

## Checklist

- Simulate fetching three URLs with different delays using an async fn, run them together with tokio::join!, and show the total time is the longest delay rather than the sum
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
