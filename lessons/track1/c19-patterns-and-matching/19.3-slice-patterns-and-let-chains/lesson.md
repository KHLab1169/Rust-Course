# Slice patterns and let chains

Match on the shape of slices with [first, .., last] and [head, tail @ ..], combine conditions with let chains in if (Rust 2024), and use matches! for quick checks.

## Idea

**Slice patterns** match on the **shape** of a slice or array. `[]` matches an empty slice, `[x]` exactly one element, `[first, second]` exactly two, and `..` stands for "any number of elements here": `[first, ..]`, `[.., last]` or `[first, .., last]`. Combine `..` with an `@` binding to capture the middle or the rest: `[head, tail @ ..]` binds the first element and a sub-slice of the remainder, a natural fit for recursive processing and for parsing command words like `["move", x, y]`.

**Let chains** (stable in the 2024 edition) combine several `let` patterns and boolean conditions in a single `if` or `while`, joined with `&&`: `if let Some(user) = find(id) && user.active && let Some(email) = &user.email { ... }`. Each binding is available in the following conditions and in the body, replacing nested `if let` pyramids with one flat condition.

The **`matches!`** macro answers "does this value match this pattern?" as a `bool`, guards included: `matches!(c, 'a'..='z' | '_')` or `matches!(response, Ok(r) if r.status == 200)`. It is ideal for `filter` closures, assertions and simple checks where a full `match` would be noise.

## How

- `[]`, `[x]`, `[a, b]`, `[first, ..]`, `[.., last]`, `[first, .., last]`.
- `[head, tail @ ..]` binds the rest as a sub-slice.
- Let chains: `if let P = a && cond && let Q = b { ... }` (edition 2024).
- `matches!(value, pattern)` and `matches!(value, pattern if guard)` return bool.
- Slice patterns on `&str` lists make command parsing readable.

## Common mistakes

**Indexing with `nums[0]` after checking `len()`.** Slice patterns check and bind in one step.

**Nested `if let` pyramids.** Use let chains (edition 2024).

**A full `match` just to get a bool.** Use `matches!`.

## Key points

- Slice patterns match shapes: `[]`, `[x]`, `[first, .., last]`, `[head, tail @ ..]`.
- They make recursive processing and word-list parsing readable.
- Let chains combine `let` patterns and conditions with `&&`.
- `matches!` returns whether a value fits a pattern.
