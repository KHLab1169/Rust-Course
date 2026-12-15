# A Fibonacci iterator

Implement Iterator for a Fib struct, then use find to get the first Fibonacci number over a limit.

Specification:
- struct Fib holds the iterator's state, and Fib::new() starts a new sequence.
- impl Iterator for Fib with type Item = u64 gives 0, 1, 1, 2, 3, 5, 8, ...: each number is the sum of the two before it.
- fn first_over(limit: u64) -> Option<u64> returns the first Fibonacci number greater than limit, using find.

Examples:
- Fib::new().take(10).collect::<Vec<u64>>() is vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
- first_over(1_000_000) is Some(1346269)

Edge cases: first_over(13) is Some(21): over means strictly greater. Each Fib::new() starts again from 0.

## Hints

- Store the current pair (a, b) in the struct.
- next returns Some(a) and moves the pair forward to (b, a + b).
- first_over is Fib::new().find(|&n| n > limit).

## Explanation

This iterator never ends on its own, which is fine because it is lazy; take and find decide when to stop. That is something a function returning a Vec could never do.
