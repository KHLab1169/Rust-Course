# Overflow on purpose

Write saturating(a, b) and wrapping(a, b): two ways to add u8 values that can't overflow.

Specification:
- Both take two u8 values and return a u8.
- saturating stops at the largest u8, 255, when the sum doesn't fit; wrapping starts again from 0 after 255.
- main is written for you: it prints 200 + 100 both ways, then 200 + 50 with saturating.

Examples:
- saturating(200, 100) returns 255
- wrapping(200, 100) returns 44
- saturating(200, 50) returns 250

Edge cases: wrapping(255, 1) is 0; when the sum fits, both return the plain sum.

## Hints

- Give both numbers the type u8; the methods are a.saturating_add(b) and a.wrapping_add(b).
- saturating_add stops at the largest u8, 255.
- wrapping_add counts on from 0 after 255, so 300 becomes 300 - 256 = 44.

## Explanation

A plain a + b would panic in a debug build, because 300 doesn't fit in a u8. Naming the behaviour you want turns overflow into a decision instead of a crash: 255 is "as much as fits", 44 is what's left after going round once. checked_add, which reports overflow as a missing value, comes back in chapter 6 with Option.
