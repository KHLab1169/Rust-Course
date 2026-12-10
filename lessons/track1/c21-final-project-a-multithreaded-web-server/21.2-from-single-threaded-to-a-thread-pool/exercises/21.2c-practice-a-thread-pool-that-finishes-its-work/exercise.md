# Practice: A thread pool that finishes its work

Write a small ThreadPool like the book's: a fixed number of workers take jobs from a shared channel.

Specification:
- ThreadPool::new(size) panics with "size must be at least 1" for 0, otherwise starts size worker threads.
- execute(&self, f) sends any FnOnce() + Send + 'static job to the workers.
- size(&self) returns the number of workers.
- Dropping the pool closes the channel and joins every worker, so all jobs sent before the drop have finished afterwards.

Examples:
- a pool of 4 running 100 jobs that each add 1 to a shared counter leaves it at 100 once the pool is dropped

Edge cases: jobs run on more than one thread when there are several workers.

## Hints

- One channel, with the receiver shared by the workers through Arc<Mutex<Receiver<Job>>>.
- Each worker loops: lock, recv, run the job; recv returns Err once the sender is gone.
- In drop, take() the sender to drop it, then join every worker.

## Explanation

Dropping the sender is the shutdown signal: recv returns Err once the channel is closed and empty, so each worker finishes the queued jobs and exits. Joining in drop is what makes "the pool went out of scope" mean "all work is done", which is the graceful shutdown the book's chapter builds.
