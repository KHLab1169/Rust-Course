# A lock-free ID generator

Write a struct IdGen { next AtomicU64 } with fn next(&self) -> u64, share it across eight threads that each take 1,000 ids, and prove that all 8,000 ids are unique.

## Hints

- fetch_add(1, Ordering::Relaxed) returns the previous value.
- Use thread::scope so threads can borrow the generator.
- Collect into a HashSet and check its length.

## Explanation

fetch_add is a single indivisible step, so no two threads can ever receive the same number, and there is no lock to contend on. Relaxed suffices because the ids do not guard any other data.

## Checklist

- Write a struct IdGen { next AtomicU64 } with fn next(&self) -> u64, share it across eight threads that each take 1,000 ids, and prove that all 8,000 ids are unique
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
