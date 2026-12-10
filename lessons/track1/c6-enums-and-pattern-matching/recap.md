# Recap: Enums and pattern matching

## Summary

- Enums list every possible variant of a value; each variant can carry its own data.
- Option<T> is Some(T) or None and replaces null; you must handle None before using the value.
- match compares a value against patterns in order and must be exhaustive.
- Patterns can bind parts of a value; _ ignores, and a name catches everything else.
- if let handles one pattern concisely; let...else binds or exits early.

## Functions

| Call | What it does |
| --- | --- |
| enum E { A, B(i32), C { x: i32 } } | Define an enum with different variant shapes. |
| Some(v) / None | The two variants of Option. |
| match value { pattern => expr } | Handle each possible pattern. |
| _ => | Catch-all arm that ignores the value. |
| if let Some(x) = opt | Run code only when the pattern matches. |
| let Some(x) = opt else { return } | Bind or leave early. |
| s.split_once('=') | Split a string at the first separator; returns an Option. |

## Next

Chapter 7 shows how to organise a growing program into modules, crates and packages.
