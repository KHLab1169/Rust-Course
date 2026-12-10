# Under the hood: futures, wakers and executors

What an async fn compiles to, the Future trait and Poll, how wakers tell an executor when to poll again, why Pin exists, and why that explains Tokio's rules about blocking and cancellation. Build a tiny executor and a timer with the standard library alone.

## Idea

An `async fn` does not run when you call it: it returns a **future**, a value that implements the `Future` trait. The trait has one method, `poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Output>`. Polling either finishes the work and returns `Poll::Ready(value)`, or gets as far as it can and returns `Poll::Pending`. The compiler turns each `async fn` into a **state machine**, an enum with one variant per `.await` where it can pause, holding the local variables that are still needed. `.await` means "poll this inner future; if it is Pending, return Pending myself and continue from here next time".

Who polls? An **executor** such as Tokio's runtime. A good executor never polls in a loop. Instead `Context` carries a **`Waker`**, and the contract is: a future that returns `Pending` must make sure `waker.wake()` is called when it is worth polling again. A socket future registers the waker with the operating system's event queue (epoll on Linux), a timer future with Tokio's timer wheel, a channel receiver with the channel. When the waker fires, the executor puts that task back on its run queue. One thread can therefore wait on thousands of tasks while using no CPU. A future that returns `Pending` without arranging a wake-up simply hangs.

**`Pin`** exists because the state machine may hold references into itself (a borrow of a local that lives in the same enum); moving it after the first poll would leave those references dangling. Once pinned, a future stays at its address until it is dropped. Simple futures with no self-references are `Unpin` and can be changed freely through the `Pin`, which is why hand-written futures over plain numbers are easy. In everyday code `pin!(fut)`, `Box::pin(fut)` and `tokio::pin!` do the pinning. Knowing this model explains Tokio's rules: never block inside a task (the executor thread cannot poll anything else), use `spawn_blocking` for CPU-heavy work, and `select!` works by polling several futures and dropping the losers, which cancels them.

## How

- `async fn f() -> T` returns `impl Future<Output = T>`; nothing happens until it is polled.
- `poll` returns `Poll::Ready(v)` or `Poll::Pending`; Pending must arrange a `cx.waker().wake()`.
- An executor polls a task, and on Pending waits until its waker fires (Tokio: OS event queue and timers).
- `pin!(fut)` or `Box::pin(fut)` to poll a future yourself; `Waker::noop()` for tests.
- Dropping a future cancels it: `select!` and timeouts rely on this.

## Common mistakes

**Calling an async fn and forgetting `.await`.** The future is created and dropped without running; the compiler warns `unused future`.

**Returning `Pending` without arranging a wake-up.** The task is never polled again and hangs silently.

**Blocking inside a task** (`std::thread::sleep`, heavy loops, blocking I/O). The executor thread cannot poll other tasks meanwhile; use `tokio::time::sleep` or `spawn_blocking`.

**Polling a future again after it returned `Ready`.** Most futures panic or misbehave; an executor stops at Ready.

## Key points

- A future is a state machine polled by an executor; `.await` pauses at Pending.
- The waker is how a Pending future asks to be polled again.
- `Pin` keeps self-referencing futures in place; most hand-written ones are `Unpin`.
- Dropping a future cancels it.
