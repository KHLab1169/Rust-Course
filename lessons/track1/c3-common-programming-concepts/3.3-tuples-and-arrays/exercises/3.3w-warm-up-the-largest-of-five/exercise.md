# Warm-up: The largest of five

A warm-up for the next problem: walk through an array and keep track of the best value so far.

Write largest(values) that takes an array of five i32 readings and returns the largest.

Examples:
- largest([3, 9, 2, 7, 5]) returns 9
- largest([8, 1, 2, 3, 4]) returns 8

Edge cases: all negative, largest([-4, -2, -9, -1, -7]) returns -1.

## Hints

- Keep one variable for the best value so far. Start it at the first reading, values[0], not at 0: with only negative readings, 0 would win by mistake.
- Loop with for v in values and compare each reading with best.
- When v > best, set best = v. After the loop, best is the answer, so end the function with best.

## Explanation

Starting from values[0] means best is always a real reading. The next problem keeps two of these, the smallest and the largest, in the same single loop.
