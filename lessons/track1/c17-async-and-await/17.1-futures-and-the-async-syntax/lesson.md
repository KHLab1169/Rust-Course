# Futures and the async syntax

What a future is, async fn and async blocks, await points, why futures do nothing until awaited, and starting a runtime. The book uses its trpl crate, a thin wrapper over Tokio; these lessons use Tokio directly, as real projects do.

## Idea

**Async** programming lets one thread make progress on many tasks that spend most of their time **waiting**: for the network, a timer, a database. Instead of blocking a thread per task, an async function **pauses** at each wait and lets other work run, resuming when its data is ready.

The building block is a **future**: a value representing a computation that will finish later. An **`async fn`** (or an `async { ... }` block) returns a future instead of running immediately. Futures are **lazy**: nothing happens until the future is **awaited** with `.await`, which runs it until it completes, pausing the current async function at that point if it has to wait. Calling an async function without `.await` does nothing at all, and the compiler warns that the future is unused.

Futures need a **runtime** to drive them: an executor that polls futures, plus the I/O and timer machinery that wakes them up. Rust's standard library defines the `Future` trait but ships no runtime; **Tokio** is the most widely used one. `#[tokio::main]` turns `async fn main` into a normal `main` that starts the runtime and runs it. Awaiting two futures one after the other runs them **sequentially**: the second starts only after the first finishes. Running them at the same time is the next lesson.

## How

- `async fn f() -> T` returns `impl Future<Output = T>`; `f().await` runs it.
- `async { ... }` blocks create futures inline.
- Futures do nothing until awaited (or spawned).
- A runtime drives futures: `#[tokio::main] async fn main()` with `tokio = { features = ["full"] }`.
- `tokio::time::sleep(d).await` waits without blocking the thread.

## Common mistakes

**Calling an async function without `.await`.** Nothing runs; the compiler warns about an unused future.

**Using `std::thread::sleep` in async code.** It blocks the whole thread and every task on it. Use `tokio::time::sleep`.

**Expecting awaits in sequence to run concurrently.** They don't; see join and spawn.

## Key points

- Async lets one thread juggle many waiting tasks.
- `async fn` and `async {}` produce lazy futures; `.await` runs them.
- A runtime such as Tokio drives futures; `#[tokio::main]` sets it up.
- Sequential awaits run one after the other.
