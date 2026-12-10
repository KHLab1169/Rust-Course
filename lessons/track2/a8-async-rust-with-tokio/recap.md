# Recap: Async Rust with Tokio

## Summary

- JoinSet manages groups of tasks and yields results as they finish; bound concurrency by awaiting before spawning more.
- spawn_blocking keeps CPU-heavy and blocking work off the async worker threads.
- Tokio's TcpListener and TcpStream, into_split and BufReader lines build servers with one task per connection.
- Use std's Mutex only when no await happens while locked; otherwise tokio::sync::Mutex.
- Semaphore limits concurrency; broadcast fans events out; watch carries a shutdown flag to every task.
- An async fn is a state machine; poll returns Ready or Pending, and Pending must arrange a waker call.
- A token bucket limits the rate, a Semaphore the requests in flight; real clients use both, plus a timeout per request.
- Test async code with a fake behind a trait and #[tokio::test(start_paused = true)]; shut down cooperatively with a watch flag.

## Functions

| Call | What it does |
| --- | --- |
| JoinSet::spawn / join_next | Manage a group of tasks. |
| tokio::task::spawn_blocking(f) | Run blocking work on a separate pool. |
| TcpListener::bind / accept | Accept async connections. |
| stream.into_split() | Separate read and write halves. |
| BufReader::new(r).lines().next_line() | Read lines asynchronously. |
| Semaphore::new(n) / acquire_owned() | Limit concurrency. |
| broadcast::channel / watch::channel | Fan-out events; share latest state. |
| tokio::signal::ctrl_c() | Wait for Ctrl+C. |
| Future::poll(self: Pin<&mut Self>, cx) | Ready(value) or Pending. |
| cx.waker().wake_by_ref() | Ask to be polled again. |
| tokio::time::timeout(d, fut) | Err(Elapsed) if fut takes longer than d. |
| watch::channel(false) | A shared latest-value flag, for shutdown. |

## Next

A09 explores macros and metaprogramming.
