# Rate-limited crawler skeleton

Simulate fetching 20 URLs where the remote server allows at most 3 concurrent requests, using a Semaphore and JoinSet, and record the maximum concurrency observed with an AtomicUsize.

Write the part that records the concurrency here first. Then, in your own project, share it between the fetching tasks and let the Semaphore keep the limit.

Specification:
- struct Gauge { current: AtomicUsize, max: AtomicUsize } is written for you, and starts with both at 0.
- fn start(&self) is called when a fetch starts: it counts the fetch as running, and raises max if more are running than ever before.
- fn finish(&self) is called when a fetch ends: one fewer is running.
- fn max(&self) -> usize returns the most fetches that were running at once.

Examples:
- After start, start, finish, start the max is 2.

Edge cases: max never goes down. Several threads may call these methods at the same moment, and no call may get lost.

## Hints

- fetch_add returns the value before the addition, so the number running now is one more.
- fetch_max stores the larger of the old value and the new one in a single step.
- In your project, acquire with permits.clone().acquire_owned().await so the permit can move into the task.

## Explanation

acquire_owned returns a permit that is not tied to a borrow of the semaphore, so it can be moved into a spawned task and released when the task ends. Measuring peak concurrency is a direct way to test the limiter.

## Checklist

- In your project, simulate fetching 20 URLs with a Semaphore and JoinSet, where at most 3 requests run at once
- All 20 fetches finish, and the recorded maximum is at most 3
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
