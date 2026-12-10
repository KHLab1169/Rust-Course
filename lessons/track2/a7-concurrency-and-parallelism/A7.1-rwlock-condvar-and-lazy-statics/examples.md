# Examples for A7.1

## Worked example: A shared cache and a lazily built table

RwLock lets many threads read at once but gives a writer exclusive access, which suits caches and configuration that are read far more often than written. LazyLock (stable since 1.80) replaces the older lazy_static and once_cell crates for global tables.

## Example 1: A read-mostly cache, a ready signal and a lazily built table

Four threads read the rates at the same time through `read()`, then one `write()` added a currency. The main thread waited on the condition variable without spinning until the loader set the flag and notified it. The prime table was built exactly once, on first access, and `OnceLock` ignored the second initialiser.

## Example 2: A bounded queue built from Mutex and Condvar

The producer blocked whenever two items were waiting and the consumer blocked when the queue was empty; each side woke the other with `notify_one`. `wait_while` re-checks its condition after every wakeup, which handles spurious wakeups correctly. This is essentially what `mpsc::sync_channel(2)` provides ready-made.
