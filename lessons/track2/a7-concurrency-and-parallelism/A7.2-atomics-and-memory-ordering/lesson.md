# Atomics and memory ordering

Atomic integers and booleans, fetch_add and compare_exchange, what Relaxed, Acquire, Release and SeqCst orderings guarantee, and a stop flag pattern.

## Idea

**Atomic types** (`AtomicBool`, `AtomicUsize`, `AtomicI64`, `AtomicPtr`...) can be shared between threads and updated **without a lock**, using special CPU instructions. Operations include `load`, `store`, `fetch_add`/`fetch_sub` (add and return the old value), `swap`, and **`compare_exchange(expected, new)`**, which updates only if the current value is still `expected` and reports whether it succeeded; it is the foundation of lock-free algorithms (retry in a loop until it succeeds). Share atomics with `Arc` or as `static`s.

Each operation takes a **memory ordering**, which controls how it is ordered relative to *other* memory operations. **`Relaxed`** guarantees only that the atomic itself is updated correctly: fine for counters and statistics where nothing else depends on the value. **`Release`** (on a store) and **`Acquire`** (on a load) form a pair: everything a thread wrote before a Release store is visible to a thread that Acquire-loads the new value. That is how a "data ready" flag safely publishes data. **`SeqCst`** adds a single global order of all SeqCst operations; it is the safest default when unsure.

Atomics are fast for simple shared counters and flags (a stop signal, request counts, IDs). For anything involving several related values, a Mutex is simpler and much less error-prone: correctness reasoning about orderings is genuinely hard.

## How

- `AtomicUsize::new(0)`; `fetch_add(1, Ordering::Relaxed)` for counters.
- `store(true, Release)` / `load(Acquire)` to publish data with a flag.
- `compare_exchange(old, new, AcqRel, Acquire)` in a retry loop for lock-free updates.
- `SeqCst` when unsure; Relaxed only for independent counters.
- Several related values: use a Mutex.

## Common mistakes

**Relaxed for flags that publish data.** Use Release on the store and Acquire on the load.

**Several atomics that must change together.** They can be seen half-updated. Use a Mutex.

**Busy-waiting for long periods.** It burns CPU; use Condvar, channels or parking.

## Key points

- Atomics update shared integers and flags without locks.
- `fetch_add`, `swap` and `compare_exchange` are the core operations.
- Relaxed for independent counters; Release/Acquire to publish; SeqCst when unsure.
- Prefer a Mutex for anything involving several values.
