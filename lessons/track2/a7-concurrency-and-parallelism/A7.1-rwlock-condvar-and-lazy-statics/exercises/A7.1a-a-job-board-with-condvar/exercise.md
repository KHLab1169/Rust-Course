# A job board with Condvar

Build a simple job board where worker threads wait on a Condvar until a job is posted to a shared Mutex<VecDeque<String>>, then take it. Post five jobs from main, then a "stop" message for each worker.

## Hints

- Share Arc<(Mutex<VecDeque<String>>, Condvar)>.
- In the worker: let mut q = lock.lock().unwrap(); while q.is_empty() { q = cvar.wait(q).unwrap(); }
- After pushing, call cvar.notify_one().

## Explanation

The while loop around wait guards against spurious wakeups, which Condvar allows. In practice a channel is simpler for this job; Condvar is the right tool when threads wait for a condition on shared state rather than for messages.

## Checklist

- Build a simple job board where worker threads wait on a Condvar until a job is posted to a shared Mutex<VecDeque<String>>
- Take it
- Post five jobs from main
- A "stop" message for each worker
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
