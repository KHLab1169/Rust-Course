# The concurrency-limited runner

Write async fn run<T: Target + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> that keeps at most concurrency requests in flight, using futures::stream with buffer_unordered. Test it with a fake target that sleeps 10 ms and tracks peak in-flight requests.

Write the same closed-loop model with plain threads here first: a fixed number of workers, each sending its next request as soon as its last one has finished. The tests bring their own fake target. Then, in your own project, write the async run with buffer_unordered, and test it with your own fake.

Specification:
- enum Outcome and trait BlockingTarget, with fn hit(&self) -> Outcome, are written for you.
- pub fn run_blocking<T: BlockingTarget + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> calls target.hit() exactly requests times, from concurrency threads at once, and returns every outcome. The order of the outcomes doesn't matter.

Examples:
- run_blocking(&target, 50, 5) returns 50 outcomes, and at no moment are more than 5 hits running.

Edge cases: a concurrency of 0 counts as 1. With fewer requests than workers, each request is still sent only once. Zero requests give an empty Vec.

## Hints

- Here: std::thread::scope, with an AtomicUsize that hands out the request numbers and a Mutex<Vec<Outcome>> for the results.
- In your project: stream::iter(0..requests).map(|_| target.hit()).buffer_unordered(concurrency).collect().await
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
