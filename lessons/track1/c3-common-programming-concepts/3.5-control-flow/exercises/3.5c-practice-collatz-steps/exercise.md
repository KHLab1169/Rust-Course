# Practice: Collatz steps

Write collatz_steps(n) that counts how many steps the Collatz rule takes to reach 1. Use a loop or while loop.

Specification:
- While n is not 1: if n is even, halve it; otherwise replace it with 3n + 1. Each change is one step.
- n is a u64 and at least 1.

Examples:
- collatz_steps(1) returns 0
- collatz_steps(6) returns 8 (6, 3, 10, 5, 16, 8, 4, 2, 1)
- collatz_steps(27) returns 111

Edge cases: collatz_steps(2) is 1.

## Hints

- Make a mutable copy: let mut n = n;
- n % 2 == 1 tests for odd.
- Count a step every time n changes, and stop when it reaches 1.

## Explanation

This is one of the exercises in Google's Comprehensive Rust. while expresses "repeat until" directly, and if as an expression picks the next value in one line.
