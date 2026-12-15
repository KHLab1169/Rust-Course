# Parallel sum

Write parallel_sum, which splits a slice into parts chunks and sums each chunk on its own scoped thread. In main, check it on the numbers 1 to 1,000,000 against the formula n(n+1)/2.

Specification:
- fn parallel_sum(data: &[u64], parts: usize) -> u64 splits data into at most parts chunks, sums each chunk on its own thread inside thread::scope, and returns the total.
- Every number is counted once, even when data.len() doesn't divide evenly by parts.
- parts is at least 1.
- In main, sum 1 to 1,000,000 with parts = 4 and print it next to n * (n + 1) / 2.

Examples:
- For the numbers 1 to 1000, parallel_sum(&data, 4) and parallel_sum(&data, 3) both return 500500.

Edge cases: an empty slice sums to 0. When parts is larger than data.len(), some chunks are simply missing: parallel_sum(&[1, 2], 5) is 3.

## Hints

- let size = data.len().div_ceil(parts).max(1); gives a chunk size that leaves nothing over (and is never 0, which chunks doesn't allow).
- Inside thread::scope, collect the handles from s.spawn into a Vec.
- Each handle's join() returns that chunk's sum; add them up.

## Explanation

The threads only borrow the chunks, which is safe because scope waits for them all. div_ceil makes sure no numbers are left over when the length does not divide evenly. For real data-parallel work, the rayon crate does this splitting for you.
