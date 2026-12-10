# Concurrency with async

Run futures at the same time with join!, spawn independent tasks with tokio::spawn, pass messages between tasks with tokio::sync::mpsc, and move ownership into async blocks.

## Idea

Concurrency comes from running several futures **at the same time**. **`tokio::join!(a, b, c)`** awaits several futures concurrently within the current task and returns all their results as a tuple once every one has finished; total time is about the longest, not the sum. `tokio::try_join!` does the same for futures returning `Result` and stops at the first error.

**`tokio::spawn(future)`** creates an independent **task**, scheduled by the runtime, possibly on another thread in the multi-threaded runtime. It returns a **`JoinHandle`**; awaiting it gives the task's result (wrapped in a Result that reports panics). Spawned tasks must own their data (`async move`) and be `Send + 'static`, like threads, because they may outlive the caller and move between threads. Tasks are very cheap (bytes, not megabytes like threads), so spawning thousands is normal.

Tasks communicate with **async channels**: `tokio::sync::mpsc::channel(capacity)` gives a sender and receiver whose `send(...).await` waits if the channel is full (back-pressure) and whose `recv().await` waits for a message, returning `None` once all senders are dropped. It is the async counterpart of the thread channels from chapter 16.

## How

- `let (a, b) = tokio::join!(fut_a, fut_b);` concurrent, same task.
- `tokio::try_join!` for Result futures, stopping at the first error.
- `let h = tokio::spawn(async move { ... }); h.await?` for independent tasks.
- Spawned futures must be `Send + 'static`: use `async move`, own the data.
- `tokio::sync::mpsc::channel(n)`: `tx.send(v).await`, `rx.recv().await` → Option.

## Common mistakes

**Spawning when `join!` would do.** For a few futures in one function, `join!` is simpler and needs no `'static`.

**Ignoring JoinHandles.** Errors and panics in tasks go unnoticed. Await them.

**Unbounded fan-out against a server.** Limit concurrency (Semaphore, bounded channels).

## Key points

- `join!` runs futures concurrently in one task; time ≈ the slowest.
- `tokio::spawn` creates independent tasks; await the JoinHandle.
- Spawned futures need `async move` and owned data.
- Async mpsc channels connect tasks with back-pressure.
