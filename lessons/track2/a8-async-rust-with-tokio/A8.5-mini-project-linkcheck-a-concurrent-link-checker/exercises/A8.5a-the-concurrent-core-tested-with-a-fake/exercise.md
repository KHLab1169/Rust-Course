# The concurrent core, tested with a fake

Create a library crate linkcheck. Define enum Status { Ok(u16), Broken(u16), Failed(String), TimedOut }, a trait Checker with fn check(&self, url: &str) -> impl Future<Output = Status> + Send, and async fn check_all(checker, urls, opts) that keeps at most opts.concurrency checks in flight, gives each one opts.timeout, and returns results in input order. Test it with a fake checker under #[tokio::test(start_paused = true)]: the peak in flight equals the limit, order is kept, and a slow URL times out.

## Hints

- cargo new linkcheck --lib; add tokio with the macros, rt-multi-thread, time, sync and test-util features.
- Spawn one task per URL into a JoinSet; inside the task, acquire_owned() a permit from an Arc<Semaphore> and wrap the check in tokio::time::timeout.
- Keep the index with each result and sort by it at the end. In the fake, AtomicUsize current and peak with fetch_max.

## Explanation

The Semaphore is acquired inside each task, so all tasks are spawned at once and the permits decide how many run; holding the permit guard until the end of the task keeps the count exact. start_paused = true replaces Tokio's clock with a virtual one that jumps ahead whenever every task is waiting, which makes the 10-second slow check time out instantly and deterministically. The peak assertion checks both directions: never above the limit, and actually using it (a version that checks one URL at a time would also stay under 4).

## Checklist

- check_all keeps at most opts.concurrency checks in flight and returns results in input order
- Each check is limited by opts.timeout and a slow one becomes Status::TimedOut
- Tests use a fake Checker and #[tokio::test(start_paused = true)], with no real network
- A test proves the peak in flight equals the limit
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
