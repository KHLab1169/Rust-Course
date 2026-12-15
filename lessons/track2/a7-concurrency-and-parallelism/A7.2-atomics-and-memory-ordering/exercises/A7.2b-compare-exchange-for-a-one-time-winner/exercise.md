# compare_exchange for a one-time winner

Several threads race to claim a prize stored in an AtomicU32 that starts at 0 (unclaimed). Use compare_exchange so exactly one thread succeeds and records its id.

Specification:
- fn race(threads: u32) -> (u32, usize) starts threads scoped threads with ids 1 to threads. Each tries once to change the prize from 0 to its own id with compare_exchange.
- It returns the prize's final value (the winner's id) and the number of threads that succeeded.
- Exactly one thread wins, every time.

Examples:
- race(16) returns (w, 1), where w is between 1 and 16.

Edge cases: race(1) returns (1, 1).

## Hints

- prize.compare_exchange(0, my_id, Ordering::AcqRel, Ordering::Acquire)
- Ok means this thread won; Err(current) tells you the winner.
- Count the Ok results across threads; it must be exactly one.

## Explanation

compare_exchange only writes if the current value is what you expect, atomically, which is the building block of lock-free algorithms. Exactly-once claims like this appear in job schedulers and leader election.
