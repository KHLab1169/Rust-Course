# The slice type

Refer to part of a String with a string slice &str, why string literals are slices, using &str parameters, and slices of arrays.

## Idea

A **slice** is a reference to a contiguous part of a collection: a view, not a copy. A **string slice**, `&str`, points into some UTF-8 text: `&s[0..5]` refers to the first five bytes of `s`. It is a pointer plus a length, so creating one is free, and because it is a reference, the borrowing rules keep it valid: you cannot clear a `String` while a slice into it is still in use.

String **literals** are slices too: `"hello"` has type `&'static str`, a slice pointing into text baked into the program binary. That is why idiomatic functions take `&str` rather than `&String`: a `&str` parameter accepts literals, whole Strings (via `&s`, thanks to automatic deref coercion) and parts of Strings, while `&String` accepts only the second.

Range syntax mirrors the rest of the language: `&s[..3]`, `&s[2..]`, `&s[..]`. Slice ranges are in **bytes**, and must fall on character boundaries: slicing `"café"` at byte 4 splits the `é` (two bytes) and panics. For text, prefer methods that work in characters or words (`split_whitespace`, `chars`, `find`). Other collections have slices too: `&v[1..3]` on a `Vec<i32>` or an array is a `&[i32]`, and functions that take `&[T]` accept arrays, vectors and parts of them alike.

## How

- `&s[a..b]` slices bytes a to b-1; `&s[..b]`, `&s[a..]`, `&s[..]`.
- Take `&str` parameters, not `&String`; take `&[T]`, not `&Vec<T>`.
- Literals are `&'static str`.
- Byte ranges must be on char boundaries; prefer `split_whitespace`, `find`, `chars` for text.
- A slice keeps its source borrowed until its last use.

## Common mistakes

**`&String` and `&Vec<T>` parameters.** They reject literals, arrays and sub-slices. Use `&str` and `&[T]`.

**Slicing text at arbitrary byte positions.** Non-ASCII characters make it panic. Use char-aware methods.

**Returning indexes into a string instead of slices.** The indexes go stale silently; slices are checked.

## Key points

- Slices are views (pointer + length) into part of a collection.
- String literals are `&'static str`; `&str` parameters accept every kind of string.
- String slice ranges are in bytes and must respect char boundaries.
- Borrowing rules keep slices valid as long as they are used.
