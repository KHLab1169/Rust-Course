# Fibonacci with loop

Write fib(n) that returns the nth Fibonacci number using a loop.

Specification:
- n is a u32; return a u64.
- fib(0) is 0 and fib(1) is 1; every later number is the sum of the two before it.
- main is written for you: it prints fib(10) and fib(50).

Examples:
- fib(10) returns 55
- fib(50) returns 12586269025

Edge cases: fib(0) is 0 and fib(2) is 1.

## Hints

- Keep two variables, a and b, starting at 0 and 1.
- Each step, the new pair is (b, a + b).
- Repeat n times with for _ in 0..n, then return a.

## Explanation

u64 matters here, because fib(50) is 12586269025, too big for a u32: adding in u32 would overflow and panic long before the end. The underscore in for _ in 0..n says you do not need the loop counter.
