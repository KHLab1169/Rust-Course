# A worker pipeline

Write run_workers, which spawns worker threads that each send a (worker_id, result) tuple back through one channel, and returns every result once all the workers have finished.

Specification:
- fn run_workers(workers: u32) -> Vec<(u32, u32)> spawns one thread for each id from 1 to workers.
- Worker id computes the sum of 1 to id * 100 and sends (id, sum) through a clone of one channel's sender.
- run_workers receives until every worker is done and returns the tuples sorted by id.
- main prints each worker's result.

Examples:
- run_workers(3) returns vec![(1, 5050), (2, 20100), (3, 45150)].

Edge cases: run_workers(0) returns an empty Vec, and must not wait forever.

## Hints

- Clone tx once per worker inside the loop, and move the clone into the thread.
- Drop the original tx before receiving, or the receiving loop never ends.
- rx.iter().collect() gathers results as they arrive; sort them before returning.

## Explanation

Forgetting drop(tx) is the most common channel bug, the program simply hangs. Channels are the core of the worker pool you will build in Chapter 21.
