# A counting macro with internal rules

Write count! that counts its arguments at compile time (count!(a, b, c) == 3) using an internal rule, then use it inside a macro that builds a fixed-size array type [T; count!(...)].

## Hints

- An internal rule like (@one $x:tt) => (1usize) turns each item into 1.
- count!($($x:tt),*) => (0usize $(+ count!(@one $x))*)
- The result is a constant expression, so it can be an array length.

## Explanation

Internal rules beginning with @ are a convention for helper patterns callers are not meant to use. Because count! expands to a constant expression, it works anywhere a compile-time number is needed.

## Checklist

- Write count! that counts its arguments at compile time (count!(a, b, c) == 3) using an internal rule
- Use it inside a macro that builds a fixed-size array type [T; count!(...)]
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
