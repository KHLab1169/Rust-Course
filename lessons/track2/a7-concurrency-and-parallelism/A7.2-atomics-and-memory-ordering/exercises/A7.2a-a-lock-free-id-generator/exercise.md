# A lock-free ID generator

Write an IdGen whose next() hands out ids from an AtomicU64, share it across eight threads that each take 1,000 ids, and prove that all 8,000 ids are unique.

Specification:
- struct IdGen { next: AtomicU64 } is written for you.
- fn next(&self) -> u64 returns the next id and moves the counter on, without a lock. An IdGen made with AtomicU64::new(1) gives 1, 2, 3 and so on.
- fn generate(threads: usize, per: usize) -> Vec<u64> makes one IdGen starting at 1, has each of threads scoped threads take per ids from it, and returns all of them.

Examples:
- generate(8, 1000) returns 8,000 ids, all different: exactly the numbers 1 to 8000, in some order.

Edge cases: generate(1, 3) returns [1, 2, 3]. generate(0, 5) returns no ids.

## Hints

- fetch_add(1, Ordering::Relaxed) returns the previous value.
- Use thread::scope so threads can borrow the generator.
- Collect into a HashSet and check its length.

## Explanation

fetch_add is a single indivisible step, so no two threads can ever receive the same number, and there is no lock to contend on. Relaxed suffices because the ids do not guard any other data.
