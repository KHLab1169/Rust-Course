# A global counter

Count how many times tracked() is called using a static AtomicUsize, then explain in a comment why this is better than static mut.

Specification:
- static CALLS: AtomicUsize = AtomicUsize::new(0); holds the count.
- fn tracked() adds 1 to CALLS, and fn calls() -> usize returns the count so far.
- Calls from any thread count, and no unsafe is needed.
- In main, call tracked() five times and print calls(). Add a comment saying why static mut would be worse: it isn't graded.

Examples:
- After five calls to tracked(), calls() is 5 higher than before.

Edge cases: four threads that each call tracked() 100 times add exactly 400.

## Hints

- static CALLS: AtomicUsize = AtomicUsize::new(0);
- CALLS.fetch_add(1, Ordering::Relaxed) adds one without unsafe; CALLS.load(Ordering::Relaxed) reads it.
- static mut needs unsafe for every access, and is a data race waiting to happen with threads.

## Explanation

Most uses of mutable global state are better served by atomics, a Mutex in a static (std::sync::LazyLock or OnceLock), or passing state explicitly. Rust 2024 makes the static_mut_refs lint deny references to static mut by default, to discourage it further.
