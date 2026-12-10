# Examples for 21.2

## Worked example: The ThreadPool

The workers share one receiver, so it sits in Arc<Mutex<...>>, and whichever worker locks it first takes the next job. Calling recv inside a let statement drops the lock guard before the job runs, so other workers are not blocked while it executes; writing while let Ok(job) = receiver.lock().unwrap().recv() would hold the lock for the whole job.

## Example 1: The ThreadPool, and why the lock must be released before running a job

Eight 100 ms jobs on four workers finished in about two rounds, so four ran at once. That only works because each worker drops the lock before running its job: the `let` statement ends the guard's life, so the next worker can receive immediately. Holding the lock while running (for example `while let Ok(job) = receiver.lock().unwrap().recv()`) would serialise the pool.

## Example 2: The mistake that serialises the pool

In a `while let`, the temporary lock guard lives until the end of the loop body, so each worker held the mutex while running its job, and the other workers waited. Four jobs on four workers took four rounds instead of one. The fix is to receive in a separate `let` statement, as in the previous example.
