# Working with any number of futures

Wait for a whole list of futures with join_all, race futures with tokio::select!, add a timeout, and yield control so long loops do not starve other tasks.

## Idea

Often the number of futures is not known in advance: one request per URL in a list. **`futures::future::join_all(iter)`** takes any number of futures and resolves to a `Vec` of their results, in the original order, when all are done. A **`tokio::task::JoinSet`** does the same for spawned tasks and lets you collect results **as they finish** with `join_next().await`.

Sometimes you want the **first** result instead of all of them. **`tokio::select!`** waits on several futures and runs the branch of whichever completes first, **cancelling** (dropping) the others. That powers patterns like "use the fastest of two mirrors", "stop when a shutdown signal arrives", or a hand-made timeout. Cancellation in Rust is simply dropping the future, so code after an `.await` point may never run; keep that in mind when a select branch loses.

Timeouts are common enough to have a helper: **`tokio::time::timeout(duration, future)`** returns `Ok(value)` if the future finishes in time and `Err(Elapsed)` otherwise, dropping the slow future. Finally, a long CPU-bound loop inside an async task never awaits, so it **starves** other tasks; insert `tokio::task::yield_now().await` occasionally, or move heavy work to `spawn_blocking`.

## How

- `join_all(futures)` → `Vec` of results in order (crate `futures`).
- `JoinSet`: `set.spawn(fut)`, then `while let Some(res) = set.join_next().await`.
- `tokio::select! { a = fut_a => ..., b = fut_b => ... }`: first wins, others dropped.
- `tokio::time::timeout(d, fut).await` → `Result<T, Elapsed>`.
- `yield_now().await` in long loops; `spawn_blocking` for heavy CPU work.

## Common mistakes

**Awaiting futures one by one in a loop.** That is sequential. Use `join_all` or a JoinSet.

**Forgetting that `select!` drops the losers.** Work in progress in those futures is cancelled.

**Long computations without awaits.** They starve other tasks; yield or use `spawn_blocking`.

## Key points

- `join_all` awaits any number of futures; results keep input order.
- `JoinSet` collects spawned tasks' results as they finish.
- `select!` takes the first to complete and cancels the rest.
- `timeout` bounds any future; yield in long loops.
