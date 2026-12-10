# Warm-up: Count the halvings

A warm-up for the next problem: a while loop that changes a number until it reaches 1, counting the steps.

Write halvings(n) that counts how many times n can be halved, with integer division, before it reaches 1.

Examples:
- halvings(8) returns 3 (8, 4, 2, 1)
- halvings(10) returns 3 (10, 5, 2, 1)

Edge cases: halvings(1) is 0; halvings(1024) is 10.

## Hints

- Parameters can't change, so make a mutable copy first: let mut n = n; and a counter: let mut steps = 0;
- Loop while n > 1. Inside, halve n with n /= 2 and add 1 to steps.
- When the loop stops, n is 1 and steps holds the answer: end the function with steps.

## Explanation

The loop condition is checked before every round, so halvings(1) never enters the loop and returns 0. The next problem uses the same loop, with a different rule for odd numbers.
