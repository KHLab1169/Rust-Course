# Recap: Common programming concepts

## Summary

- Variables are immutable by default; mut allows change, and shadowing makes a new variable with the same name.
- Constants use const, need a type, and are named in SCREAMING_SNAKE_CASE.
- Scalar types are integers (i8 to i128, u8 to u128, isize, usize), f32 and f64, bool and char.
- Tuples group mixed types; arrays hold a fixed number of one type and check every index.
- Functions declare parameter and return types; the last expression without a semicolon is the return value.
- if needs a bool and can be used as a value; loop can return a value with break; for is the safest way to loop.

## Functions

| Call | What it does |
| --- | --- |
| let mut x = 0; | A variable you can change. |
| const MAX: u32 = 100; | A compile-time constant. |
| x.checked_add(y) | Add and get None on overflow. |
| (a, b) = tuple / tuple.0 | Destructure a tuple or read one field. |
| [0; 5] / arr.len() / arr.get(i) | Repeat a value, count items, index without panicking. |
| break value / 'label | Return a value from loop; break out of an outer loop. |
| for i in (1..4).rev() | Loop over a range backwards. |

## Next

Chapter 4 explains ownership, the idea that makes Rust different from every language you have used before. Take it slowly.
