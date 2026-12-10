# Practice: Dice without a crate

Write a tiny random-number generator so tests can use repeatable rolls.

Specification:
- next_seed(seed) returns seed * 6364136223846793005 + 1442695040888963407, using wrapping arithmetic so it never panics on overflow.
- roll(seed) returns a die value from 1 to 6: take next_seed(seed), shift it right by 33 bits, take the remainder after dividing by 6, and add 1. Return it as a u64.

Examples:
- next_seed(0) returns 1442695040888963407
- roll(0) returns 6

Edge cases: next_seed(u64::MAX) must not panic.

## Hints

- Use seed.wrapping_mul(...) and .wrapping_add(...): plain * would panic on overflow in a debug build.
- roll calls next_seed, then shifts with >> 33.
- Then % 6 gives 0 to 5, and + 1 turns that into 1 to 6.

## Explanation

The rand crate does this properly; a fixed seed makes results repeatable, which is exactly what tests need. Debug builds panic on integer overflow, so the wrapping_ methods state that wrapping is intended. The high bits of this kind of generator are the most random, hence the shift.
