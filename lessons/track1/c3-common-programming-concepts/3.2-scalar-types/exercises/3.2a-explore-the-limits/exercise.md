# Explore the limits

Print the minimum and maximum values of i8, u8, i32 and u64 using the MIN and MAX constants.

## Hints

- Every integer type has associated constants, for example i8::MIN.
- Print with println!("i8: {} to {}", i8::MIN, i8::MAX);
- Notice that unsigned types always start at 0.

## Explanation

An n-bit signed type holds -(2^(n-1)) to 2^(n-1) - 1, and an unsigned one holds 0 to 2^n - 1. Picking the smallest type that fits is rarely worth it; i32 is a good default and usize is used for indexes and lengths.

## Checklist

- Print the minimum and maximum values of i8, u8, i32 and u64 using the MIN and MAX constants
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
