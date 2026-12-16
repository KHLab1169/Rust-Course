# Predict the sizes

Before running, predict size_of for (u8, u32), [u16; 5], Option<&i32>, Result<u32, u8> and a struct { a: u8, b: u64, c: u8 }. Then check, and explain any surprise.

Specification:
- fn predicted() -> [usize; 5] returns your five predictions in bytes, in the order above, written as plain numbers.
- struct S and a main that prints your predictions next to the real sizes are written for you. Write your predictions down before you run anything.

Examples:
- For the types u8, u32 and u64, the sizes are 1, 4 and 8.

## Hints

- Fields are aligned to their size, which adds padding.
- Rust may reorder struct fields to reduce padding.
- References are never null, so Option<&T> has a niche.

## Explanation

A C compiler would make S 24 bytes because it keeps field order; Rust reorders to b, a, c and needs only 16. Use #[repr(C)] when you need a fixed layout, for example for FFI.

## Checklist

- Your predictions were written down before you ran it
- You can say why Option<&i32> is no bigger than &i32
- You can explain every size that surprised you
