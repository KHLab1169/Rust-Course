# Strings and UTF-8

String versus &str, building strings with push_str, + and format!, why strings cannot be indexed by position, and iterating over chars and bytes.

## Idea

Rust has two main string types. **`String`** is an owned, growable, heap-allocated UTF-8 buffer: you can push to it and change it. **`&str`** (a string slice) is a borrowed view into UTF-8 text owned by someone else: a `String`, or text baked into the binary for literals. Functions usually take `&str` and return `String`; `&String` converts to `&str` automatically.

Build strings with `push_str` (append a `&str`), `push` (append a `char`), `format!` (like `println!` but returning a `String`, the most readable way to combine values), or `+`, which takes ownership of its left side: `s1 + &s2` moves `s1` and reuses its buffer. `to_string()`, `String::from` and `.to_owned()` turn a `&str` into a `String`.

A Rust string is a sequence of **UTF-8 bytes**, and characters take 1 to 4 bytes each. That is why **strings cannot be indexed** with `s[0]`: a byte position does not identify a character, and returning one byte of "é" would be wrong. Instead, choose the unit you mean: `.bytes()` for raw bytes, `.chars()` for Unicode scalar values, and for user-perceived characters ("grapheme clusters", like a flag emoji or an accented letter built from two code points) the `unicode-segmentation` crate. `len()` returns the number of **bytes**.

## How

- `String::new()`, `String::from("x")`, `"x".to_string()`, `format!(...)`.
- `push_str(&str)`, `push(char)`, `s1 + &s2` (moves s1), `insert_str`, `replace`, `trim`.
- `len()` is bytes; `chars().count()` is characters.
- No `s[i]`; iterate `.chars()` or `.bytes()`; slice with byte ranges on char boundaries.
- Take `&str` parameters; return `String`.

## Common mistakes

**Assuming `len()` counts characters.** It counts bytes. Use `.chars().count()`.

**Slicing text at a byte position.** A position inside a multi-byte character panics.

**Using `+` in loops.** Use `push_str` or collect into a String; `format!` for combinations.

## Key points

- `String` owns growable UTF-8 text; `&str` borrows it.
- Build with `push_str`, `push`, `+` (moves the left side) and `format!`.
- Strings are UTF-8 bytes: no integer indexing, `len()` is in bytes.
- Choose `.chars()` or `.bytes()` to iterate in the unit you mean.
