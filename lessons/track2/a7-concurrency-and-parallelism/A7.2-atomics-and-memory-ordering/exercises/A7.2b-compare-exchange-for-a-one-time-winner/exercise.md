# compare_exchange for a one-time winner

Several threads race to claim a prize stored in an AtomicU32 that starts at 0 (unclaimed). Use compare_exchange so exactly one thread succeeds and records its id; every other thread sees who won.

## Hints

- prize.compare_exchange(0, my_id, Ordering::AcqRel, Ordering::Acquire)
- Ok means this thread won; Err(current) tells you the winner.
- Count the Ok results across threads; it must be exactly one.

## Explanation

compare_exchange only writes if the current value is what you expect, atomically, which is the building block of lock-free algorithms. Exactly-once claims like this appear in job schedulers and leader election.

## Checklist

- Several threads race to claim a prize stored in an AtomicU32 that starts at 0 (unclaimed)
- Use compare_exchange so exactly one thread succeeds and records its id; every other thread sees who won
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
