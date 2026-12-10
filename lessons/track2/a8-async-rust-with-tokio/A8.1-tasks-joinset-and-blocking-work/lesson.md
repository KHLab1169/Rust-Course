# Tasks, JoinSet and blocking work

Spawn and manage many tasks with JoinSet, run blocking or CPU-heavy work with spawn_blocking, the multi-threaded and current-thread runtimes, and how async-std and smol compare.

## Idea

In Tokio, a **task** is a lightweight unit of concurrent work, created with `tokio::spawn` and scheduled by the runtime. The default **multi-threaded runtime** (from `#[tokio::main]`) runs tasks on a pool of worker threads with work stealing; `#[tokio::main(flavor = "current_thread")]` runs everything on one thread (simpler, and fine for many I/O-bound programs). Spawned tasks must be `Send + 'static` on the multi-threaded runtime.

**`JoinSet`** manages a dynamic group of tasks: spawn into it, then `join_next().await` returns results in **completion order**; dropping the set **aborts** any tasks still running, which makes cleanup automatic. Use it for "fetch these N things concurrently and handle each as it finishes".

The cardinal rule of async is: **never block the runtime**. Each worker thread runs many tasks by switching at `.await` points; a blocking call (`std::thread::sleep`, synchronous file or database I/O, a long CPU loop) freezes every task on that thread. Move such work to **`tokio::task::spawn_blocking(|| ...)`**, which runs it on a separate pool of threads meant for blocking and returns a future of the result; for heavy CPU parallelism, rayon inside `spawn_blocking` is a common combination.

## How

- `tokio::spawn(async move { ... })` returns a `JoinHandle<T>`; await it for the result.
- `JoinSet`: `set.spawn(fut)`, `while let Some(res) = set.join_next().await`; dropping aborts.
- Multi-thread (default) vs `flavor = "current_thread"` runtimes.
- `spawn_blocking(|| heavy())` for blocking or CPU-heavy work.
- Never call blocking functions directly in async code.

## Common mistakes

**Blocking calls in async code.** Every task on the thread stalls. Use async APIs or `spawn_blocking`.

**Forgetting that dropping a JoinSet aborts its tasks.** Keep it alive until the work is done.

**Spawning non-`Send` futures on the multi-thread runtime.** Holding an `Rc` or a std MutexGuard across `.await` makes the future non-Send.

## Key points

- Tasks are cheap; `tokio::spawn` runs them on the runtime's workers.
- JoinSet collects results as tasks finish and aborts on drop.
- Never block the runtime; `spawn_blocking` for blocking or heavy CPU work.
- Choose multi-thread or current-thread runtimes deliberately.
