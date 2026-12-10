# Defining enums and Option

Enums whose variants hold different data, methods on enums, and the Option enum that replaces null.

## Idea

An **enum** defines a type by listing its possible **variants**: a value is exactly one of them. `enum IpAddr { V4(u8, u8, u8, u8), V6(String) }` says an address is either a version 4 address holding four bytes or a version 6 address holding a string. Unlike enums in many languages, each Rust variant can carry **its own data**, of different shapes: none, a tuple, or named fields. That makes enums perfect for modelling "one of several kinds of thing", such as messages, commands, events or states.

Enums can have methods in `impl` blocks, just like structs, and they are usually handled with `match` (next lesson), which forces you to deal with every variant.

The most important enum in the standard library is **`Option<T>`**: `Some(value)` or `None`. Rust has **no null**: a value that might be missing has type `Option<T>`, which is a different type from `T`, so the compiler stops you from using it as if it were always present. To get at the inner value you must handle the `None` case, with `match`, `if let`, or methods like `unwrap_or`, `map` and `?`. The billion-dollar mistake of null-pointer errors becomes a compile-time check.

## How

- `enum Name { A, B(i32), C { x: i32, y: i32 } }`; create with `Name::B(5)`.
- Put methods on enums in `impl` blocks.
- `Option<T>` = `Some(T)` or `None`; no null in safe Rust.
- Get the value out by handling `None`: `match`, `if let`, `unwrap_or`, `map`.
- `Option<T>` and `T` are different types; the compiler keeps them apart.
- The standard library has a second enum built the same way: `Result<T, E>`, with the variants `Ok(T)` for success and `Err(E)` for failure. `parse` already returned one in chapter 2. Your own functions can return one too, such as `fn parse_age(text: &str) -> Result<u32, String>`, and the caller matches on `Ok(age)` and `Err(message)`. Chapter 9 covers error handling with Result in depth.

## Common mistakes

**Separate structs plus a "kind" field.** An enum with data per variant models it directly and safely.

**Sentinel values like -1 or "" for "missing".** Use `Option`.

**Calling `.unwrap()` everywhere.** It panics on `None`; handle the case or use `unwrap_or`, `?`, `if let`.

## Key points

- Enums list variants; each variant can carry different data.
- Enums get methods like structs and are handled with `match`.
- `Option<T>` replaces null: `Some(value)` or `None`.
- The compiler forces you to handle `None` before using the value.
