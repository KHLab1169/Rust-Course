# Declarative macros in depth

All the fragment specifiers (expr, ident, ty, tt, pat, literal, block), nested repetition, recursive and internal rules, hygiene, $crate paths, and exporting macros from a library.

## Idea

A declarative macro (`macro_rules!`) is a set of **rules**, each a pattern and an expansion. The compiler tries the rules in order and uses the first whose pattern matches the tokens it was given. Patterns capture pieces with **fragment specifiers**: `$e:expr` (an expression), `$i:ident` (a name), `$t:ty` (a type), `$p:pat` (a pattern), `$l:literal`, `$b:block`, `$v:vis` (a visibility such as `pub`), `$m:meta` (an attribute's contents), and `$t:tt`, a single **token tree** (one token, or a bracketed group), which matches almost anything and powers the most flexible macros.

**Repetition** is written `$( ... ),*` (zero or more, comma-separated) or `$( ... );+` (one or more, semicolon-separated); the expansion repeats the same way, and repetitions can nest. Macros can call themselves **recursively**, consuming input a piece at a time, and **internal rules** (by convention starting with `@name`) hide helper steps inside one macro.

Macros are **hygienic** for local variables: a `let x` inside an expansion can't clash with the caller's `x`. Item names (functions, types) are not hygienic, so macros that generate items take the names as `$name:ident`. In a library, mark a macro `#[macro_export]` to make it available at the crate root, and refer to your own items inside it as **`$crate::path`** so the macro works wherever it's called from.

## How

- `macro_rules! name { (pattern) => { expansion }; ... }`; rules are tried top to bottom.
- Specifiers: `expr ident ty pat literal block vis meta tt`.
- Repetition: `$( $x:expr ),*`, `$( ... );+`, `$(,)?` for an optional trailing comma.
- Recursion and internal rules (`(@step ...) => ...`) for multi-stage macros.
- `#[macro_export]` and `$crate::` in libraries.

## Common mistakes

**Macros where a function would do.** Use a macro only for what functions can't express (variable arguments, generating items, new syntax).

**Using `tt` everywhere.** Specific specifiers like `expr` and `ident` give better errors.

**Bare paths in exported macros.** Use `$crate::` so the macro works in other crates.

## Key points

- Rules are tried in order; fragment specifiers capture typed pieces of syntax.
- Repetition and recursion handle any number of inputs.
- Local variables are hygienic; item names are not.
- Export with `#[macro_export]` and refer to items via `$crate`.
