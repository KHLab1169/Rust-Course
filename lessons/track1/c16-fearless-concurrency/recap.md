# Recap: Fearless concurrency

## Summary

- thread::spawn runs a closure on a new thread; join waits for it and returns its value.
- move closures give threads ownership; thread::scope lets threads borrow because it waits for them.
- Channels (mpsc) pass ownership of messages between threads; clone the sender for several producers.
- Mutex<T> allows one thread at a time; the guard unlocks when dropped; Arc<T> shares it between threads.
- Send and Sync mark what may cross or be shared between threads; the compiler enforces them.
- Rust prevents data races at compile time, but deadlocks and logic races are still yours to avoid.

## Functions

| Call | What it does |
| --- | --- |
| thread::spawn(move \|\| ...) | Start a thread. |
| handle.join() | Wait for a thread and get its result. |
| thread::scope(\|s\| s.spawn(...)) | Threads that can borrow local data. |
| mpsc::channel() / sync_channel(n) | Unbounded or bounded channel. |
| tx.send(v) / rx.recv() / for v in rx | Send and receive messages. |
| Arc::new(Mutex::new(v)) | Shared, lockable data. |
| m.lock().unwrap() | Lock and get a guard. |

## Next

Chapter 17 introduces async programming, a different way to handle many tasks at once without a thread per task.
