# Shared state with Mutex and Arc

Lock a Mutex to get a guard, the guard unlocking on drop, why Rc does not work across threads, sharing with Arc, and deadlocks to watch out for.

## Idea

The other way to cooperate is **shared state** protected by a lock. A **`Mutex<T>`** (mutual exclusion) wraps data so that only one thread at a time can access it. `mutex.lock()` waits until the lock is free and returns a **`MutexGuard`**, a smart pointer to the data; when the guard is dropped (at the end of its scope), the lock is released automatically. You cannot forget to unlock, and you cannot reach the data without locking, because the data is inside the Mutex.

To share one Mutex between threads, it needs several owners. `Rc` is not thread-safe, so Rust provides **`Arc<T>`** (atomically reference counted): the same idea with an atomic counter, safe to clone across threads. `Arc<Mutex<T>>` is the standard pattern for shared mutable state.

`lock()` returns a `Result`: if a thread panicked while holding the lock, the Mutex is **poisoned**, and other threads get an error, since the data may be half-updated; most code calls `.unwrap()` or `.expect()`. Keep critical sections **short** (lock, update, release) to avoid slowing other threads, and beware **deadlocks**: two threads each holding one lock and waiting for the other's. Always taking locks in the same order prevents them. For simple counters, atomic types (`AtomicUsize`) avoid locks entirely.

## How

- `let m = Arc::new(Mutex::new(value));` clone the Arc for each thread.
- `let mut guard = m.lock().unwrap(); *guard += 1;` unlocks when the guard drops.
- Arc is the thread-safe Rc; Rc cannot cross threads.
- Keep critical sections short; drop guards early with a block or `drop(guard)`.
- Avoid deadlocks: consistent lock order; consider atomics or channels.

## Common mistakes

**Using Rc with threads.** The compiler refuses; use Arc.

**Holding a guard while doing slow work.** Other threads wait. Copy what you need and release.

**Taking two locks in different orders in different threads.** Deadlock. Fix one order.

## Key points

- `Mutex<T>` guards data; `lock()` returns a guard that unlocks on drop.
- `Arc<Mutex<T>>` shares mutable state across threads.
- Poisoned locks signal a panic mid-update.
- Short critical sections and consistent lock order avoid contention and deadlocks.
