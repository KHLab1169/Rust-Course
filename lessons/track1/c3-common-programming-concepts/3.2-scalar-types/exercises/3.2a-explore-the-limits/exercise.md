# Explore the limits

Write limits() that returns the minimum and maximum values of i8, u8, i32 and u64, using the MIN and MAX constants instead of typing the numbers.

Specification:
- Return a String with four lines, one per type, in the form "TYPE: MIN to MAX", in the order i8, u8, i32, u64.
- Lines are separated by \n, with no newline at the end.
- main is written for you: it prints what limits() returns.

Examples:
- The first line is "i8: -128 to 127"
- The second line is "u8: 0 to 255"

Edge cases: don't type the numbers yourself: one wrong digit in 18446744073709551615 is easy to miss, and the constants can't be wrong.

## Hints

- Every integer type has associated constants, for example i8::MIN and i8::MAX.
- format! builds one String from several values: format!("i8: {} to {}", i8::MIN, i8::MAX).
- Put \n between the lines inside one format! string, and pass all eight values after it.

## Explanation

An n-bit signed type holds -(2^(n-1)) to 2^(n-1) - 1, and an unsigned one holds 0 to 2^n - 1, which is why every unsigned type starts at 0. Picking the smallest type that fits is rarely worth it; i32 is a good default and usize is used for indexes and lengths.
