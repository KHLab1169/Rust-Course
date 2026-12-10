# Streams, async traits and threads

Streams as asynchronous iterators, processing them with StreamExt, the Future trait, Pin and Unpin at a high level, and choosing between threads and async tasks.

## Idea

A **stream** is the asynchronous version of an iterator: it produces a sequence of values over time, each possibly after a wait. Ticks from a timer, messages from a channel, lines from a socket and rows from a database query are all streams. The `Stream` trait lives in the `futures` crate (and Tokio's `tokio-stream`), with extension traits (`StreamExt`) providing iterator-like adaptors: `next().await`, `map`, `filter`, `take`, `then` (an async map), and `collect`. Process a stream with `while let Some(item) = stream.next().await`.

Under the hood, the **`Future` trait** has one method, `poll`, which the runtime calls; it returns `Poll::Ready(value)` or `Poll::Pending` (plus a promise to wake the task later). `async fn` writes these state machines for you. Some futures must not move in memory once polled, because they hold references into themselves; **`Pin`** expresses that guarantee. You will meet `Pin` mostly in error messages and signatures (`Pin<Box<dyn Future>>`); `Box::pin(fut)` or the `pin!` macro usually solves them.

Async and threads complement each other. Async excels at many concurrent I/O waits; threads (or `spawn_blocking`, which runs work on a dedicated thread pool) suit CPU-heavy work and blocking libraries. Since Rust 1.75, traits can have `async fn` methods directly.

## How

- `use futures::StreamExt;` then `stream.next().await`, `map`, `filter`, `take`, `collect`.
- Channels become streams with wrappers (e.g. `ReceiverStream`); timers with intervals.
- `Future::poll` returns `Ready` or `Pending`; `async` builds the state machine.
- `Pin` keeps self-referential futures in place; `Box::pin`/`pin!` fix most errors.
- `spawn_blocking` for CPU-heavy or blocking code; `async fn` in traits is supported.

## Common mistakes

**Blocking calls inside async code.** They freeze every task on the thread. Use async APIs or `spawn_blocking`.

**Implementing Future by hand for everyday code.** `async fn` writes the state machine for you.

**Panicking at Pin errors.** `Box::pin(fut)` or `pin!(fut)` resolves most of them.

## Key points

- Streams are async iterators; `StreamExt` gives `next`, `map`, `filter`, `take`.
- Futures are polled state machines returning Ready or Pending.
- `Pin` keeps self-referential futures in place.
- Combine async for I/O with threads or `spawn_blocking` for CPU work.
