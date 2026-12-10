# Scalar types

Signed and unsigned integers and their sizes, integer overflow, floating-point numbers, the numeric operators, booleans and the four-byte char.

## Idea

Rust's **scalar types** are single values: integers, floating-point numbers, booleans and characters. Integers come in signed (`i8`, `i16`, `i32`, `i64`, `i128`, `isize`) and unsigned (`u8` … `u128`, `usize`) sizes; the number is the width in bits, and `isize`/`usize` match the machine's pointer size (used for indexes and lengths). Without other information, integers default to `i32` and floats to `f64`.

Every integer type has a fixed range, so arithmetic can **overflow**: `255u8 + 1` does not fit. In debug builds Rust panics on overflow; in release builds it wraps around silently. When overflow is possible and you care, say what you want explicitly: `checked_add` returns `None` on overflow, `saturating_add` clamps to the maximum, `wrapping_add` wraps, and `overflowing_add` returns the result and a flag.

Floats (`f32`, `f64`) follow IEEE 754, with the usual surprises (`0.1 + 0.2` is not exactly `0.3`). Integer division truncates towards zero (`-7 / 2 == -3`) and `%` gives the remainder. Rust **never converts numbers implicitly**: adding an `i32` to an `f64` is a compile error, and you convert with `as` (which can truncate) or the safer `From`/`TryFrom`. A `bool` is `true` or `false`. A `char` is a single Unicode scalar value, 4 bytes, written in single quotes: `'a'`, `'é'`, `'🦀'`.

## How

- Integers default to `i32`, floats to `f64`; suffixes like `10u8` or `2.5f32` pick a type.
- Overflow: debug panics, release wraps; use `checked_`, `saturating_`, `wrapping_` methods to choose.
- Integer `/` truncates towards zero; `%` is the remainder.
- No implicit conversion: `x as f64`, `u8::try_from(n)`, `i64::from(x)`.
- `char` is a Unicode scalar value (4 bytes); `'a'` is a char, `"a"` a string.

## Common mistakes

**Assuming overflow panics in release builds.** It wraps silently. Use checked or saturating arithmetic when it matters.

**Converting with `as` without thinking.** It truncates and wraps. Prefer `try_from` when values may not fit.

**Comparing floats with `==`.** Compare within a tolerance.

## Key points

- Fixed-width integers (`i8`…`u128`, `isize`/`usize`) and floats (`f32`, `f64`).
- Overflow: panic in debug, wrap in release; choose behaviour with checked/saturating/wrapping methods.
- No implicit numeric conversion; use `as`, `From` or `TryFrom`.
- `char` is a 4-byte Unicode scalar value.

## Figures

14 marbles: three full bags of 4 and 2 left over. 14 / 4 is 3 and 14 % 4 is 2.

Seconds split into full minutes with / 60 and seconds left with % 60, for 61, 59, 125 and 180.

3661 seconds: 3661 / 3600 is 1 hour with 61 left over; 61 / 60 is 1 minute with 1 second left over.
