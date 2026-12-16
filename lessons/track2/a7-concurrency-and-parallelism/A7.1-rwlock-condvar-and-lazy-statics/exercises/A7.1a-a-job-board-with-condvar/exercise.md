# A job board with Condvar

Build a job board where worker threads wait on a Condvar until a job is posted to a shared queue, then take it. Post five jobs from main, then a "stop" message for each worker.

Specification:
- struct Board { jobs: Mutex<VecDeque<String>>, posted: Condvar } and Board::new() are written for you.
- fn post(&self, job: &str) adds the job to the end of the queue and wakes a waiting worker.
- fn take(&self) -> String removes and returns the oldest job. While the queue is empty it waits on the Condvar.
- fn run(workers: usize, jobs: &[&str]) -> Vec<String> starts that many worker threads, posts every job, then posts "stop" once for each worker. A worker takes jobs until it gets "stop". When every worker has stopped, run returns the jobs they took, in any order, without the "stop" messages.

Examples:
- run(2, &["a", "b", "c"]) returns "a", "b" and "c" in some order.

Edge cases: with no jobs, every worker still stops and run returns an empty list. A thread can wake up from wait although nothing was posted, and take must then go on waiting. There is always at least one worker.

## Hints

- In take: let mut jobs = self.jobs.lock().unwrap(); while jobs.is_empty() { jobs = self.posted.wait(jobs).unwrap(); }
- In post, push to the back of the queue, then call self.posted.notify_one().
- In run, use thread::scope so the workers can borrow the board, and collect the finished jobs in a Mutex<Vec<String>>.

## Explanation

The while loop around wait guards against spurious wakeups, which Condvar allows. In practice a channel is simpler for this job; Condvar is the right tool when threads wait for a condition on shared state rather than for messages.
