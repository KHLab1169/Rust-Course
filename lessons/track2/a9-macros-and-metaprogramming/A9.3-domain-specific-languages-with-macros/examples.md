# Examples for A9.3

## Worked example: A tiny routing DSL

The macro only rearranges syntax; the handlers are ordinary closures, so the compiler still checks their types. A good DSL makes the common case read like a configuration file, while staying plain Rust underneath.

## Example 1: A routing DSL that expands to a match

Each line of the routing table became an `if` block inside a closure, so the "DSL" is checked like any Rust code: a handler returning the wrong type would be an ordinary type error. `stringify!` turned the bare `GET` token into a string to compare against. The table reads like a configuration file but costs nothing at run time.

## Example 2: tt munching, and the builder alternative

The `html!` macro munched one tag or literal at a time, accumulating string pieces in `@acc` and recursing into nested braces, and the result is a compile-time constant. The builder does a similar job with ordinary methods, which gives better errors and editor completion; for most APIs that trade-off favours the builder.
