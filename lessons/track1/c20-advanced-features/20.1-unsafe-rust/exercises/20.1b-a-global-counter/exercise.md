# A global counter

Count how many times a function is called using a static AtomicUsize, then explain in a comment why this is better than static mut.

## Hints

- static CALLS: AtomicUsize = AtomicUsize::new(0);
- CALLS.fetch_add(1, Ordering::Relaxed) increments it without unsafe.
- static mut needs unsafe for every access and is a data race waiting to happen with threads.

## Explanation

Most uses of mutable global state are better served by atomics, a Mutex in a static (std::sync::LazyLock or OnceLock), or passing state explicitly. Rust 2024 makes the static_mut_refs lint deny references to static mut by default, to discourage it further.

## Checklist

- Count how many times a function is called using a static AtomicUsize
- Explain in a comment why this is better than static mut
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
