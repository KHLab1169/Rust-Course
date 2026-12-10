# Build the core

Implement latency statistics and a concurrency-limited runner over the Target trait, both fully tested with a fake target and no network.

## Idea

The core of the load tester has two parts: a **runner** that performs N requests with at most C in flight, and the **statistics** that turn outcomes into a summary. Both are pure logic once the network is behind the `Target` trait.

The runner is a natural fit for Tokio: spawn the requests as tasks and cap how many run at once with a **`Semaphore`** of C permits (or, equivalently, keep a `JoinSet` topped up to C tasks). Each task records its own latency with `Instant::now()` around the call. Collect outcomes as they finish, and measure the **wall-clock** time of the whole run to compute throughput. With a fake target that sleeps for a scripted latency, tests can check precise properties: all N requests ran, concurrency never exceeded C, and the total time is about N/C × latency.

For statistics, sort the successful latencies once and read percentiles by **nearest rank**; count statuses in a `BTreeMap` so reports list them in order. Edge cases matter for a tool people trust: no successful responses (percentiles are `None`), one request, all errors. Each gets a test.

## How

- Share the target with `Arc`; spawn one task per request.
- Limit in-flight requests with `Semaphore::new(concurrency)`.
- Time each call with `Instant`; time the whole run for throughput.
- Sort latencies once; nearest-rank percentiles; `BTreeMap` for status counts.
- Test with a fake target: counts, peak concurrency, timing, edge cases.

## Common mistakes

**Spawning all requests without a limit.** That's a burst of N, not concurrency C. Use a Semaphore.

**Timing from before acquiring the permit.** Queue time isn't request latency; start the clock after.

**Untested edge cases.** Empty runs and all-error runs are exactly when users need correct output.

## Key points

- A Semaphore caps requests in flight; JoinSet collects outcomes.
- Time each request and the whole run separately.
- Nearest-rank percentiles over sorted latencies.
- Fake targets make the core fully testable.
