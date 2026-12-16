# The concurrent core, tested with a fake

Create a library crate linkcheck. Its core, check_all(checker, urls, opts), keeps at most opts.concurrency checks in flight, gives each one opts.timeout, and returns results in input order. A trait Checker with fn check(&self, url: &str) -> impl Future<Output = Status> + Send lets you test it with a fake.

Write the part that keeps the limit and the order here first, against a small trait that the tests can fake without Tokio. Then, in your own project, build check_all on it with a JoinSet, a timeout for each check, and a fake Checker under #[tokio::test(start_paused = true)].

Specification:
- enum Status and trait Running, with start(index, url), in_flight() and next_done(), are written for you.
- async fn check_limited<R: Running>(running: &mut R, urls: Vec<String>, concurrency: usize) -> Vec<(String, Status)> starts a check for every URL, with at most concurrency in flight at once, and returns each URL with its status, in the order of urls.

Examples:
- For ["a", "b"], where b finishes first, the result still lists a before b.

Edge cases: a concurrency of 0 counts as 1. The same URL may be in the list twice, and then it is checked twice. An empty list gives an empty result.

## Hints

- Before each start, wait with next_done().await while in_flight() has reached the limit. After the loop, drain the rest.
- Keep the index with each result and sort by it at the end.
- In your project: cargo new linkcheck --lib; add tokio with the macros, rt-multi-thread, time, sync and test-util features.
- Wrap each check in tokio::time::timeout. In the fake Checker, count with AtomicUsize current and peak, and fetch_max.

## Explanation

The Semaphore is acquired inside each task, so all tasks are spawned at once and the permits decide how many run; holding the permit guard until the end of the task keeps the count exact. start_paused = true replaces Tokio's clock with a virtual one that jumps ahead whenever every task is waiting, which makes the 10-second slow check time out instantly and deterministically. The peak assertion checks both directions: never above the limit, and actually using it (a version that checks one URL at a time would also stay under 4).

## Checklist

- In your project, check_all keeps at most opts.concurrency checks in flight and returns results in input order
- Each check is limited by opts.timeout and a slow one becomes Status::TimedOut
- Tests use a fake Checker and #[tokio::test(start_paused = true)], with no real network
- A test proves the peak in flight equals the limit
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
