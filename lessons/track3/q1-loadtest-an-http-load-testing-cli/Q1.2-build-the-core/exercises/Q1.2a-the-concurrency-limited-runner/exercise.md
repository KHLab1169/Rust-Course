# The concurrency-limited runner

Write async fn run<T: Target + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> that keeps at most concurrency requests in flight, using futures::stream with buffer_unordered. Test it with a fake target that sleeps 10 ms and tracks peak in-flight requests.

## Hints

- stream::iter(0..requests).map(|_| target.hit()).buffer_unordered(concurrency).collect().await
- The fake keeps two AtomicUsize values, current and peak.
- Assert outcomes.len() == requests and peak <= concurrency.

## Explanation

buffer_unordered is exactly the closed-loop model many load testers use, a fixed number of virtual users each issuing the next request as soon as the last finishes. The fake target proves the limit without any network, so the test is fast and never flaky.

## Checklist

- Write async fn run<T: Target + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> that keeps at most concurrency requests in flight, using futures::stream with buffer_unordered
- The test checks that there is one outcome per request, and that the peak is no higher than concurrency
- Test it with a fake target that sleeps 10 ms and tracks peak in-flight requests
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
