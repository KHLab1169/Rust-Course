# Practice: Running totals and rotation

Write running_total(values) and rotate_left(values, k).

Specification:
- running_total returns a new Vec where each element is the sum of all values up to and including that position.
- rotate_left(values: &mut [i32], k) changes the values in place, moving the first k elements to the end. k may be larger than the length (wrap around).

Examples:
- running_total(&[1, 2, 3, 4]) returns vec![1, 3, 6, 10]
- rotate_left on [1, 2, 3, 4, 5] with k = 2 gives [3, 4, 5, 1, 2]

Edge cases: an empty vector stays empty for both; k = 7 on 5 elements is the same as k = 2.

## Hints

- Keep a running sum in a mutable variable and push it after each addition.
- Slices and vectors have a rotate_left method; you only need to handle k.
- k % len wraps k into range; check for an empty vector first to avoid dividing by zero.

## Explanation

Taking &[i32] for input and &mut [i32] for in-place change makes each function's effect clear from its signature. The modulo handles big k values, and the empty check prevents the division-by-zero panic that % 0 would cause.
