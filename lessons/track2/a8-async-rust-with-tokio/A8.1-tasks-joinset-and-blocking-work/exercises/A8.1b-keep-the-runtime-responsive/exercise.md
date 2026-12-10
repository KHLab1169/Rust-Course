# Keep the runtime responsive

Show the difference between computing a slow hash inside an async task and inside spawn_blocking by running a ticker task that prints every 10 ms on a current-thread runtime.

## Hints

- #[tokio::main(flavor = "current_thread")] makes the effect easy to see.
- The ticker uses tokio::time::interval.
- With the slow work inline, the ticker stops printing until it finishes.

## Explanation

On the current-thread runtime there is only one worker, so inline slow work stops every other task. Multi-threaded runtimes hide the problem until all workers are blocked, which is why the habit of using spawn_blocking matters.

## Checklist

- Show the difference between computing a slow hash inside an async task and inside spawn_blocking by running a ticker task that prints every 10 ms on a current-thread runtime
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
