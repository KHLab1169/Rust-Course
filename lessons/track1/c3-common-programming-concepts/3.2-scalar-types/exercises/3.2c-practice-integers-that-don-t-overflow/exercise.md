# Practice: Integers that don't overflow

Write average_u8(a, b) and percent_of(part, whole).

Specification:
- average_u8 returns the average of two u8 values, rounded down, without overflowing: 200 + 100 doesn't fit in a u8.
- percent_of returns part as a percentage of whole as an f64, or 0.0 when whole is 0. Check for 0 first: never divide by it.

Examples:
- average_u8(200, 100) returns 150
- percent_of(1, 4) returns 25.0
- percent_of(3, 0) returns 0.0

Edge cases: average_u8(255, 255) is 255; average_u8(0, 1) is 0.

## Hints

- Start with average_u8: 200 + 100 = 300 doesn't fit in a u8 (its largest value is 255). Make the numbers wider first: u16::from(a) + u16::from(b) can hold 510.
- Divide that sum by 2, then turn it back into a u8 with as u8. The average is never bigger than the larger input, so it always fits.
- For percent_of, check whole == 0 first with if whole == 0 { 0.0 } else { ... }. Otherwise convert before dividing: 1 / 4 in integers is 0, but f64::from(1) / f64::from(4) is 0.25. Multiply by 100.0.

## Explanation

Widening before adding avoids the overflow that would panic in a debug build. Halving each value first looks clever but loses the half when both are odd. Converting to f64 before dividing keeps the fraction that integer division throws away.
