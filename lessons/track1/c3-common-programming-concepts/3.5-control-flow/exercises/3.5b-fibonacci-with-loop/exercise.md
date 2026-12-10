# Fibonacci with loop

Write fib(n: u32) -> u64 that returns the nth Fibonacci number using a loop (fib(0) = 0, fib(1) = 1). Print fib(10) and fib(50).

## Hints

- Keep two variables, a and b, starting at 0 and 1.
- Each step, the new pair is (b, a + b).
- Repeat n times with for _ in 0..n, then return a.

## Explanation

u64 matters here, because fib(50) is 12586269025, too big for a u32. The underscore in for _ in 0..n says you do not need the loop counter.

## Checklist

- Write fib(n: u32) -> u64 that returns the nth Fibonacci number using a loop (fib(0) = 0, fib(1) = 1)
- Print fib(10) and fib(50)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
