# Macros

How macros differ from functions, declarative macros with macro_rules and repetition, hygiene, and an overview of the three kinds of procedural macros (derive, attribute-like and function-like).

## Idea

**Macros** are code that writes code at compile time. You have used them since `println!`: they take a variable number of arguments, can introduce new syntax, and expand into ordinary Rust before type checking. Functions can't do either: a function has a fixed signature and runs at run time. The cost is that macros are harder to write, read and debug, so reach for them only when a function or generic will not do.

**Declarative macros** (`macro_rules!`) work by pattern matching on code. Each rule has a matcher and a transcriber: `($x:expr) => { ... }`. **Fragment specifiers** say what each piece may be: `expr` (an expression), `ident` (a name), `ty` (a type), `tt` (any single token tree), `literal`, `block`, `pat`. **Repetition** `$( ... ),*` matches zero or more comma-separated items (`+` for one or more), and the transcriber repeats code for each. Macros are **hygienic**: variables they introduce cannot clash with the caller's.

**Procedural macros** are Rust functions that receive a token stream and return one, compiled in a separate crate. They come in three kinds: **custom derive** (`#[derive(Serialize)]`), **attribute-like** (`#[route(GET, "/")]`) and **function-like** (`sql!(SELECT ...)`). Most programmers use them far more than they write them; Track 2's macro module covers writing one.

## How

- `macro_rules! name { (pattern) => { expansion }; ... }`.
- Fragments: `$e:expr`, `$i:ident`, `$t:ty`, `$x:tt`, `$l:literal`, `$b:block`, `$p:pat`.
- Repetition: `$( $x:expr ),*` in the matcher, `$( ... )*` in the transcriber; add `$(,)?` for a trailing comma.
- Hygiene keeps macro-internal names separate from the caller's.
- Procedural macros: derive, attribute and function-like, in a `proc-macro` crate.

## Common mistakes

**Writing a macro when a function or generic would do.** Macros are harder to read and debug.

**Forgetting repetition separators.** `$( $x:expr ),*` needs commas between items; add `$(,)?` to allow a trailing one.

**Expecting macros to see types.** They work on tokens before type checking.

## Key points

- Macros generate code at compile time and accept flexible syntax.
- `macro_rules!` matches patterns of fragments and repeats with `$(...)*`.
- Hygiene prevents name clashes between macro and caller.
- Procedural macros (derive, attribute, function-like) transform token streams.
