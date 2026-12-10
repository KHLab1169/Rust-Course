# Domain-specific languages with macros

When a macro DSL is worth it, designing readable syntax with tt munching, keeping DSLs type-checked by expanding to ordinary Rust, and alternatives such as builder APIs.

## Idea

A **domain-specific language** (DSL) built with macros lets code read like the problem domain: a routing table, an HTML template, a state machine or a test table. Well-known examples are `vec![]`, `println!`, `html!` in Yew and `sqlx::query!`. A DSL is worth it when the same structure is written many times and the plain-Rust version is noisy; it is not worth it for one-off code, because every DSL is new syntax that readers, tools and error messages must cope with.

Design principles: keep the syntax close to Rust so it's guessable; **expand to ordinary Rust** (functions, match arms, structs), so the type checker validates everything the user wrote; and produce clear errors for common mistakes with `compile_error!`.

The core technique for declarative DSLs is **tt munching**: the macro matches the first piece of its input, emits code for it, and recursively calls itself on the rest (`$($rest:tt)*`), often accumulating output in an internal rule. Before reaching for a DSL, consider a **builder API** (`Router::new().route("/", get(index))`): it is plain Rust with full IDE support and good errors, and it's what axum and most libraries choose.

## How

- Use a DSL for repeated structure; otherwise prefer functions and builders.
- Expand to plain Rust so types are checked.
- tt munching: handle one item, recurse on `$($rest:tt)*`.
- Accumulate output with internal rules (`(@acc [...] ...)`).
- Add `compile_error!` rules for common mistakes.

## Common mistakes

**A DSL for something written once.** The new syntax costs more than it saves.

**DSLs that hide types.** Expand to plain Rust so the compiler checks user code.

**Deep recursion on long inputs.** tt munchers hit the recursion limit; keep inputs modest or use a proc macro.

## Key points

- DSLs pay off for repeated, structured code.
- Expand to ordinary Rust so everything is type-checked.
- tt munching processes input piece by piece, recursively.
- Builder APIs are often the better alternative.
