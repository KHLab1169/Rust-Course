# RwLock, Condvar and lazy statics

Read-heavy sharing with RwLock, waiting for a condition with Condvar, one-time initialisation with OnceLock and LazyLock, and keeping lock scopes short.

## Idea

Beyond `Mutex`, std offers synchronisation tools for specific patterns. **`RwLock<T>`** allows **many readers or one writer**: `read()` returns a shared guard and several threads can hold one at once, while `write()` waits for exclusive access. It suits read-heavy data such as configuration or caches. For short critical sections a Mutex is often just as fast, so measure before switching.

**`Condvar`** (condition variable) lets threads **wait for a condition** without busy-looping: a thread locks a Mutex, checks a condition, and calls `condvar.wait(guard)` (or `wait_while`), which releases the lock and sleeps until another thread calls `notify_one`/`notify_all`. It is the building block of bounded queues, barriers and "wait until ready" logic; always re-check the condition after waking, because wakeups can be spurious.

**One-time initialisation**: **`OnceLock<T>`** holds a value set at most once, safely from any thread (`get_or_init(|| ...)`), and **`LazyLock<T>`** wraps that in a static that initialises on first access: `static TABLE: LazyLock<HashMap<..>> = LazyLock::new(|| build())`. They replace the `lazy_static` and `once_cell` crates for global caches, compiled regexes and configuration loaded once.

## How

- `RwLock`: `read()` for shared access, `write()` for exclusive; best for read-heavy data.
- `Condvar` with a `Mutex`: `wait_while(guard, |state| condition)`, `notify_one`/`notify_all`.
- Re-check conditions after waking (spurious wakeups); `wait_while` does it for you.
- `OnceLock::get_or_init` for set-once values; `static X: LazyLock<T> = LazyLock::new(...)` for lazy globals.
- Avoid holding guards across slow work.

## Common mistakes

**RwLock by default.** It has overhead; Mutex is often as fast for short sections. Measure.

**Waiting on a Condvar without re-checking the condition.** Use `wait_while`.

**Global mutable state everywhere.** LazyLock/OnceLock are for set-once data; pass state explicitly otherwise.

## Key points

- RwLock allows many readers or one writer.
- Condvar lets threads sleep until a condition changes.
- `wait_while` handles spurious wakeups.
- OnceLock and LazyLock initialise values exactly once, safely.
