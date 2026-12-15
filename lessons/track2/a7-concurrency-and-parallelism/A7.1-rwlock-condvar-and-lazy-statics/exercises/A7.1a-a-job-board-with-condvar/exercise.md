# A job board with Condvar

Build a simple job board where worker threads wait on a Condvar until a job is posted to a shared Mutex<VecDeque<String>>, then take it. Post five jobs from main, then a "stop" message for each worker.

## Hints

- Share Arc<(Mutex<VecDeque<String>>, Condvar)>.
- In the worker: let mut q = lock.lock().unwrap(); while q.is_empty() { q = cvar.wait(q).unwrap(); }
- After pushing, call cvar.notify_one().

## Explanation

The while loop around wait guards against spurious wakeups, which Condvar allows. In practice a channel is simpler for this job; Condvar is the right tool when threads wait for a condition on shared state rather than for messages.

## Checklist

- Build a job board where worker threads wait on a Condvar until a job is posted to a shared Mutex<VecDeque<String>>, then take it
- Each worker waits in a while loop that checks the queue again after waking
- All five jobs are taken once each, and every worker stops
- Post five jobs from main, then a "stop" message for each worker
- cargo build shows no warnings
- cargo clippy has nothing to report
