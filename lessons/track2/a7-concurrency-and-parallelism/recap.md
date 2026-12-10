# Recap: Concurrency and parallelism

## Summary

- RwLock suits read-heavy shared data; Condvar lets threads wait for a condition; LazyLock and OnceLock initialise globals once.
- Copy values out of guards and release locks before slow work such as I/O.
- Atomics change single values without locks; Relaxed for counters, Acquire/Release to publish data, SeqCst when unsure.
- compare_exchange is the building block for lock-free claims and updates.
- rayon parallelises iterator chains safely; measure, because small workloads can get slower.
- thread::scope lets threads borrow local data; split work with chunks and merge per-thread results.
- Two locks at once: always lock in one global order, and never lock the same Mutex twice.

## Functions

| Call | What it does |
| --- | --- |
| RwLock::read() / write() | Shared or exclusive access. |
| cvar.wait(guard) / notify_one() | Wait for and signal a condition. |
| LazyLock::new(\|\| ...) | A value initialised on first use. |
| AtomicU64::fetch_add(1, Relaxed) | Lock-free increment. |
| compare_exchange(old, new, ..) | Write only if the value is old. |
| v.par_iter() / into_par_iter() | A parallel iterator (rayon). |
| .fold(init, f).reduce(init, merge) | Per-thread accumulation, then merge. |
| thread::scope(\|s\| s.spawn(..)) | Threads that may borrow; all joined at the end. |
| slice.chunks(n) | Contiguous pieces of at most n items (n > 0). |
| usize::div_ceil(n) | Division rounding up, for chunk sizes. |

## Next

A08 covers the async ecosystem in depth with Tokio.
