# To panic or not to panic

Guidelines for choosing panic or Result, when unwrap is acceptable, and encoding rules in types such as a Guess that can only hold 1 to 100.

## Idea

When should code panic and when should it return a `Result`? The default for a function that can fail is **`Result`**: it lets the caller decide, and callers know their situation better than you do. Panicking is appropriate when continuing would be wrong or dangerous: a **bug** in the program (a broken invariant, an impossible state), a violated **contract** that the caller was told about (like indexing past the end), or bad state that code cannot recover from.

`unwrap` and `expect` are acceptable in a few places: examples and prototypes, tests (a panic is a test failure), and when you have information the compiler lacks, such as parsing a hard-coded valid IP address. In that last case, `expect` should explain why it cannot fail: `"127.0.0.1".parse::<IpAddr>().expect("hard-coded address is valid")`.

The best tool is often to **encode rules in types**. Instead of checking "is this a number from 1 to 100?" in every function, create a `Guess` type whose constructor validates once (returning a `Result`, or panicking if out-of-range values are a programming error), with a private field so no other code can create an invalid one. Every function that takes a `Guess` then knows the value is valid, and the check is never forgotten or duplicated. This "parse, don't validate" approach is one of the most powerful habits in Rust.

## How

- Return `Result` for failures the caller can expect or handle.
- Panic for bugs, broken invariants and violated documented contracts.
- `expect("reason it can't fail")` for values you know are valid.
- Validate once in a constructor; keep the field private; pass the type around.
- Document panics in a `# Panics` section of the doc comment.

## Common mistakes

**Panicking in library code on bad input.** Callers cannot recover. Return `Result`.

**Re-checking the same rule in every function.** Validate once in a type's constructor.

**Bare `unwrap()` on values you "know" are fine.** Use `expect` with the reason.

## Key points

- Return `Result` for expected failures; panic for bugs and broken contracts.
- `unwrap`/`expect` are fine in tests, prototypes and provably safe cases.
- Encode rules in types with private fields and validating constructors.
- Once validated, the type carries the guarantee everywhere.
