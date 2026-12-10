# Core syntax self-test

A quick, timed check of variables, types, functions, control flow, ownership and borrowing. If anything here takes more than a few minutes, revisit the matching Track 1 chapter.

## Idea

This self-test runs through the core of the language in one program, so you can spot gaps quickly. **Bindings** are immutable unless `mut`; shadowing creates new bindings. **Types** are inferred locally but always explicit in function signatures; integers don't convert implicitly. **Expressions** produce values, including blocks, `if` and `match`; the last expression without a semicolon is a block's value.

**Ownership**: every value has one owner; assigning or passing a heap-owning value moves it; `Copy` types are copied; `.clone()` is explicit. **Borrowing**: `&T` many at once or `&mut T` alone, and references never outlive their data. **Slices** (`&str`, `&[T]`) borrow parts of collections, and idiomatic functions take them as parameters. **Errors**: `Option` for absence, `Result` for failure, `?` to propagate, panics only for bugs.

If any line of the example surprises you, or any of the compile errors below are not immediately clear, revisit the matching chapter of Track 1 before continuing: everything in Track 2 builds on these rules being second nature.

## How

- Immutable by default; `mut` when needed; shadow to transform.
- Signatures are explicit; no implicit numeric conversion.
- Moves for heap types, copies for `Copy` types, clones explicit.
- Borrow with `&`/`&mut`; take `&str`/`&[T]` parameters.
- `Option`/`Result` with `?`; panic only on bugs.

## Common mistakes

**Taking `Vec<String>` by value just to read it.** Take `&[String]` or `&[&str]`.

**Moving out of a vector with indexing.** Borrow (`&names[0]`) or clone.

**Returning references to locals.** Return owned values, or borrow from an input.

## Key points

- Immutability, explicit signatures and expression-oriented code.
- Ownership and moves; borrowing rules; slices as parameters.
- `Option`, `Result` and `?` for absence and failure.
- If the self-test surprises you, revisit Track 1 first.
