# Data parallelism with rayon

Turn iterator chains into parallel ones with par_iter, parallel sorting, reductions, when parallelism helps and when overhead dominates, and Amdahl's law.

## Idea

**rayon** makes data parallelism almost effortless. Replace `.iter()` with **`.par_iter()`** (or `into_par_iter()`, `par_iter_mut()`) and the iterator chain runs on a pool of worker threads, one per core, with work stealing to balance load. The rest of the chain looks the same: `map`, `filter`, `sum`, `collect`, `for_each`. Rayon also offers `par_sort` and `par_sort_unstable`, `par_chunks`, and **`rayon::join(a, b)`** to run two closures in parallel (handy for divide-and-conquer like parallel quicksort).

It is safe for the same reason threads are: closures must be `Send + Sync`, so the compiler rejects chains that would share mutable state without synchronisation. Reductions are expressed with `sum`, `reduce` or `fold`, never by mutating an outer variable.

Parallelism helps when there is **enough CPU work per item** and many items: image processing, parsing many files, simulations, heavy maps over large collections. It does **not** help, and can hurt, for tiny workloads (thread coordination costs more than the work), for I/O-bound work (use async), or when the chain is dominated by a sequential step. Measure in release mode before and after.

## How

- `use rayon::prelude::*;` then `.par_iter()`, `.into_par_iter()`, `.par_iter_mut()`.
- Same adaptors: `map`, `filter`, `sum`, `reduce`, `collect`, `for_each`.
- `par_sort_unstable`, `par_chunks`; `rayon::join(a, b)` for two tasks.
- Closures must be `Send + Sync`; reduce instead of mutating shared variables.
- Worth it for CPU-heavy items; measure in release mode.

## Common mistakes

**Parallelising tiny workloads.** Coordination costs more than the work. Measure.

**par_iter for I/O-bound work.** Threads block; use async instead.

**Accumulating into outer variables.** Use `sum`, `reduce`, `fold`, or collect.

## Key points

- `par_iter` turns iterator chains into parallel ones with work stealing.
- Same adaptors, plus `par_sort` and `rayon::join`.
- The compiler enforces thread safety; reduce instead of mutating.
- Parallelism pays off for CPU-heavy items; measure first.
