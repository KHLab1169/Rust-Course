# An example program with structs

Refactor a rectangle-area program from loose variables to a tuple to a struct, and use dbg! and derived Debug to inspect values.

## Idea

The Book's rectangle program shows why structs matter by refactoring the same calculation three times. Version one passes `width` and `height` as two loose parameters: nothing says they belong together. Version two uses a tuple `(u32, u32)`: grouped, but `dims.0` and `dims.1` hide which is which, so swapping them is an easy, silent bug. Version three defines `struct Rectangle { width: u32, height: u32 }` and passes `&Rectangle`: grouped and labelled, and the function signature now reads like the problem.

Printing a struct needs a format. `{}` uses the `Display` trait, which you write by hand when there is a sensible user-facing form. For developers, add `#[derive(Debug)]` and print with `{:?}`, or `{:#?}` for a pretty, multi-line layout.

The **`dbg!`** macro is the debugging companion: `dbg!(expression)` prints the file, line, the expression's source text and its value to standard error, then **returns** the value, so it can wrap part of a larger expression without changing the program (`let area = dbg!(width * 2) * height;`). Pass a reference (`dbg!(&rect)`) when you do not want it to take ownership. Remove `dbg!` calls before committing; that is what `println!` and logging are for.

## How

- Group related values in a struct; pass `&Struct` to functions that read them.
- `#[derive(Debug)]` then `{:?}` or `{:#?}`.
- Implement `Display` for user-facing output (lesson 10.2 covers traits).
- `dbg!(expr)` prints file:line, the expression and its value to stderr, and returns the value.
- `dbg!(&value)` to avoid moving it.

## Common mistakes

**Loose parameters or tuples for related data.** Order mix-ups compile silently. Use a struct.

**`dbg!(value)` on a value you still need.** It moves non-Copy values. Use `dbg!(&value)`.

**Leaving `dbg!` calls in committed code.** Clippy can warn about them (`clippy::dbg_macro`).

## Key points

- Structs make related data grouped and labelled; signatures document themselves.
- `#[derive(Debug)]` with `{:?}` and `{:#?}` prints structs for developers.
- `dbg!` shows file, line, expression and value, and returns the value.
- Borrow with `&` when passing structs to functions that only read them.
