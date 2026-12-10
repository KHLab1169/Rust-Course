# Graceful shutdown and cleanup

Implement Drop for ThreadPool so it closes the channel and joins every worker, store the sender in an Option so it can be dropped first, and stop the server after a fixed number of requests to watch the shutdown.

## Idea

A server should shut down **gracefully**: stop accepting new work, let in-flight requests finish, and then stop the worker threads cleanly, instead of having the process killed mid-request. In the thread pool, that logic belongs in **`impl Drop for ThreadPool`**, so it happens automatically whenever the pool goes out of scope.

Shutdown has two steps. First, **close the channel** by dropping the sender: each worker's `recv()` then returns `Err` once the queue is empty, which tells it to leave its loop. Second, **join every worker** so the program waits for them to finish their current job. Ownership makes both steps slightly tricky, because `drop` only receives `&mut self`, and you cannot move a field out of a borrowed struct. The Book's solution stores the sender as **`Option<Sender<Job>>`** and each worker's thread as `Option<JoinHandle<()>>` (or drains the vector), so `take()` can move them out, leaving `None` behind.

The demo server then stops after two requests with `listener.incoming().take(2)`, and the logs show the shutdown sequence: the pool is dropped at the end of `main`, the channel closes, each worker reports that it is disconnecting, and the joins complete. The same pattern (signal, drain, join) applies to any service with background workers.

## How

- `sender: Option<mpsc::Sender<Job>>`; `execute` uses `self.sender.as_ref().unwrap()`.
- In `Drop`: `drop(self.sender.take());` closes the channel.
- Then `for worker in self.workers.drain(..) { worker.thread.join().unwrap(); }`.
- Workers exit their loop when `recv()` returns `Err`.
- Demo: `incoming().take(2)` to stop after two requests.

## Common mistakes

**Letting the process exit with workers mid-job.** Join them in `Drop`.

**Joining before closing the channel.** Workers wait for jobs forever and the join never returns.

**Moving fields out of `&mut self`.** Store them in `Option` and use `take()`.

## Key points

- Graceful shutdown: stop accepting work, finish in-flight jobs, join workers.
- Put shutdown logic in `Drop` so it happens automatically.
- Close the channel first, then join.
- `Option` + `take()` moves owned fields out inside `drop`.
