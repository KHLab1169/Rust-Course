# Practice: Send jobs to threads

Write run_jobs(jobs) that runs each boxed job on its own thread and returns the results in the original order.

Specification:
- jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>. The Send bound is what lets a job move to another thread.
- Start all threads first, then collect the results in the same order as the jobs.
- If a job panics, its result is None; the others still return Some(value). Return Vec<Option<i32>>.

Examples:
- three jobs returning 1, 2 and 3 give [Some(1), Some(2), Some(3)]

Edge cases: an empty Vec returns an empty Vec.

## Hints

- thread::spawn accepts any FnOnce + Send + 'static, so a boxed job can be passed straight in.
- join() returns Err when the thread panicked; .ok() turns that into None.
- Collect the handles into a Vec before joining, or the jobs run one after another.

## Explanation

Send is the compiler's proof that a value may move to another thread; Rc, for example, isn't Send, so a job that captured one wouldn't compile. A panic in a thread doesn't crash the program: join reports it, and here it becomes None.
