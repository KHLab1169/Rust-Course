# Predict the sizes

Before running, predict size_of for (u8, u32), [u16; 5], Option<&i32>, Result<u32, u8> and a struct { a: u8, b: u64, c: u8 }. Then check, and explain any surprise.

## Hints

- Fields are aligned to their size, which adds padding.
- Rust may reorder struct fields to reduce padding.
- References are never null, so Option<&T> has a niche.

## Explanation

A C compiler would make S 24 bytes because it keeps field order; Rust reorders to b, a, c and needs only 16. Use #[repr(C)] when you need a fixed layout, for example for FFI.

## Checklist

- Before running, predict size_of for (u8, u32), [u16; 5], Option<&i32>, Result<u32, u8> and a struct { a: u8, b: u64, c: u8 }
- Then check, and explain any surprise
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
