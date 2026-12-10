# Rate-limited crawler skeleton

Simulate fetching 20 URLs where the remote server allows at most 3 concurrent requests, using a Semaphore and JoinSet, and record the maximum concurrency observed with an AtomicUsize.

## Hints

- Acquire with permits.clone().acquire_owned().await so the permit can move into the task.
- Increment an AtomicUsize when a fetch starts, decrement when it ends, and update a max with fetch_max.
- Assert the max is at most 3.

## Explanation

acquire_owned returns a permit that is not tied to a borrow of the semaphore, so it can be moved into a spawned task and released when the task ends. Measuring peak concurrency is a direct way to test the limiter.

## Checklist

- Simulate fetching 20 URLs where the remote server allows at most 3 concurrent requests, using a Semaphore and JoinSet, and record the maximum concurrency observed with an AtomicUsize
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
