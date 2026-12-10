# A worker pipeline

Spawn three worker threads that each receive the same job description and send back a (worker_id, result) tuple through one channel. The main thread prints all results once all workers finish.

## Hints

- Clone tx once per worker inside a loop.
- Drop the original tx in main, or the receiving loop never ends.
- for (id, r) in rx { ... } collects results as they arrive.

## Explanation

Forgetting drop(tx) is the most common channel bug, the program simply hangs. Channels are the core of the worker pool you will build in Chapter 21.

## Checklist

- Spawn three worker threads that each receive the same job description and send back a (worker_id, result) tuple through one channel
- The main thread prints all results once all workers finish
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
