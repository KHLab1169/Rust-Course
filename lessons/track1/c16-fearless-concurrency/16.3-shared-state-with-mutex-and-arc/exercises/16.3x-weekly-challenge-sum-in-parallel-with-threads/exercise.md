# Weekly challenge: Sum in parallel with threads

This challenge mixes chapter 16: spawning threads, moving data into them and joining their results.

Write parallel_sum(data, parts) that splits data into parts chunks, sums each chunk on its own thread, and adds the results.

Specification:
- Use std::thread::spawn with a move closure, and join every handle.
- parts is at least 1; chunks may be uneven (use chunks(size) with size rounded up).

Examples:
- parallel_sum(vec![1, 2, 3, 4, 5], 2) returns 15
- parallel_sum((1..=1000).collect(), 4) returns 500500

Edge cases: an empty Vec returns 0.

## Hints

- data.len().div_ceil(parts) gives a chunk size that covers everything.
- For each chunk, copy it with to_vec() and move it into thread::spawn(move || ...).
- Collect the JoinHandles in a Vec, then join each one and sum the results.

## Explanation

Moving an owned copy into each thread satisfies the borrow checker without Arc, because no thread outlives its data. Joining every handle both waits for the work and returns each partial sum.
