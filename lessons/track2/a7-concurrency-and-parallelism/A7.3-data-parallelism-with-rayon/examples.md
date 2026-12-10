# Examples for A7.3

## Worked example: par_iter in one line

Changing iter to par_iter (or into_par_iter) splits the work across a thread pool sized to your CPU, and the borrow checker still guarantees there are no data races. Exact times depend on your machine. Parallelism pays off for CPU-heavy work on many items; for tiny workloads the coordination overhead can make it slower.

## Example 1: par_iter in one line, with the same answer

Changing `(1..limit)` to `(1..limit).into_par_iter()` spread the work over all cores and produced exactly the same result. Timings vary by machine (and this build is unoptimised), so only the conclusions are printed. `par_sort_unstable` and a parallel `sum` show that most iterator vocabulary carries over unchanged.

## Example 2: Mutating shared state from a parallel closure

Rayon's closures run on several threads at once, so they must be `Fn`, and mutating the captured `total` is rejected (cannot assign to a captured variable in an `Fn` closure). This is a data race the compiler stops at build time. The idiomatic version is a reduction: `(1..1000u64).into_par_iter().sum::<u64>()`.
