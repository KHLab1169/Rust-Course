# A Fibonacci iterator

Implement Iterator for a Fib struct so Fib::new().take(10).collect::<Vec<u64>>() gives the first ten Fibonacci numbers. Then find the first Fibonacci number over one million with find.

## Hints

- Store the current pair (a, b) in the struct.
- next returns Some(a) and moves the pair forward to (b, a + b).
- Fib::new().find(|&n| n > 1_000_000)

## Explanation

This iterator never ends on its own, which is fine because it is lazy; take and find decide when to stop. That is something a function returning a Vec could never do.

## Checklist

- Implement Iterator for a Fib struct so Fib::new().take(10).collect::<Vec<u64>>() gives the first ten Fibonacci numbers
- Then find the first Fibonacci number over one million with find
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
