# From single-threaded to a thread pool

Show the problem with a slow /sleep route, design a ThreadPool API first, build it from Workers that pull jobs from a shared channel, and type jobs as Box<dyn FnOnce() + Send + 'static>.

## Idea

A single-threaded server handles one request at a time, so one slow request blocks everyone. Adding a `/sleep` route that waits five seconds shows it: while it sleeps, even `/` has to wait. Spawning a new thread per connection fixes that but has no limit: a flood of requests would create thousands of threads and exhaust the machine.

A **thread pool** keeps a fixed number of worker threads waiting for jobs. The Book designs the API first, the way you'd want to use it: `let pool = ThreadPool::new(4); pool.execute(|| handle(stream));`, mirroring `thread::spawn`. Then it builds the implementation to fit. `ThreadPool::new(size)` creates a **channel** and `size` **Workers**; each Worker owns a thread that loops, receiving jobs from the channel and running them. A job is a boxed closure: `type Job = Box<dyn FnOnce() + Send + 'static>;`. `execute` boxes the closure and sends it down the channel.

Since every worker receives from the same channel and the receiver can't be cloned, it is shared as **`Arc<Mutex<Receiver<Job>>>`**: a worker locks the mutex, takes the next job, and **releases the lock before running the job** (by letting the guard drop at the end of the `let` statement), so other workers can pick up jobs concurrently. This is the producer-consumer pattern from chapter 16, applied.

## How

- Design the API first: `ThreadPool::new(n)`, `pool.execute(closure)`.
- `type Job = Box<dyn FnOnce() + Send + 'static>;`
- Workers share `Arc<Mutex<mpsc::Receiver<Job>>>`.
- Worker loop: `let job = receiver.lock().unwrap().recv();` then run the job outside the lock.
- Validate `size > 0` in `new` (or return a Result from `build`).

## Common mistakes

**One thread per connection without a limit.** A burst of requests exhausts the machine. Use a pool.

**Holding the mutex while running the job.** The pool becomes single-threaded. Receive in its own statement.

**Designing the implementation before the API.** Write how you want to call it first.

## Key points

- A thread pool runs jobs on a fixed set of workers.
- Jobs are `Box<dyn FnOnce() + Send + 'static>` sent through a channel.
- Workers share the receiver as `Arc<Mutex<Receiver<Job>>>`.
- Release the lock before running each job.
