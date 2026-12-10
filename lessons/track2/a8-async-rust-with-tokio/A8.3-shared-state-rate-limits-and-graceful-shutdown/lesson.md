# Shared state, rate limits and graceful shutdown

tokio::sync Mutex and RwLock versus std's, Semaphore for rate limiting, broadcast and watch channels, and shutting down on Ctrl+C with a shutdown signal shared by every task.

## Idea

Async code needs async-aware synchronisation. **`tokio::sync::Mutex`** can be held across `.await` points (its `lock()` is itself async), while **`std::sync::Mutex`** must not be held across an await: its guard isn't `Send`, and holding it while the task sleeps blocks other tasks. The common advice: use std's Mutex for short, synchronous critical sections (it is faster), and Tokio's when you truly must hold the lock across an await. `tokio::sync::RwLock` is the async read-write lock.

**`Semaphore`** limits concurrency: create one with N permits, and each task `acquire()`s a permit before doing limited work (calling an API, opening a file); the permit is released when dropped. It is the standard tool for rate limiting and for capping parallel connections.

Tokio's channels cover the common patterns: **`mpsc`** (many producers, one consumer, bounded for back-pressure), **`oneshot`** (a single reply, for request/response between tasks), **`broadcast`** (every receiver gets every message: events, chat), and **`watch`** (receivers see the latest value only: configuration, status, shutdown). **Graceful shutdown** combines them: listen for Ctrl+C with `tokio::signal::ctrl_c()`, send a shutdown signal on a `watch` or `broadcast` channel (or a `CancellationToken`), have tasks `select!` on it, and wait for them to finish before exiting.

## How

- std `Mutex` for short sync sections; `tokio::sync::Mutex` when held across `.await`.
- `Semaphore::new(n)`; `let _permit = sem.acquire().await?;` limits concurrency.
- Channels: `mpsc` (queue), `oneshot` (one reply), `broadcast` (fan-out), `watch` (latest value).
- Shutdown: `ctrl_c()` → signal via `watch`/`broadcast` → tasks `select!` → await them.
- Keep critical sections short; never block inside them.

## Common mistakes

**Holding std locks across `.await`.** Non-Send futures and stalled tasks. Drop the guard first.

**Unlimited concurrency against external services.** Use a Semaphore.

**Exiting without waiting for tasks.** Signal shutdown, then await them.

## Key points

- std Mutex for short sync sections; Tokio's Mutex across awaits.
- Semaphores cap concurrency for rate limiting.
- mpsc, oneshot, broadcast and watch channels fit different patterns.
- Graceful shutdown: signal, select, then await every task.
