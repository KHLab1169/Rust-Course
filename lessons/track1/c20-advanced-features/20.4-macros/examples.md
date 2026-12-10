# Examples for 20.4

## Worked example: A vec-like macro and a hashmap literal

Macros run at compile time on code, not values, so they can take any number of arguments and generate items such as functions or impls. $x:expr matches an expression; $( ... ),* repeats for each comma-separated item. Procedural macros are Rust functions in their own crate that receive and return token streams; #[derive(Debug)] and serde's #[derive(Serialize)] are the ones you use most.

## Example 1: A vec-like macro, a hashmap literal and a generated function

`my_vec!` has two rules: one for no arguments and one for a comma-separated list (with an optional trailing comma), whose `$( v.push($x); )+` repeats once per expression. `map!` uses the custom `=>` syntax a function could never accept, and `getter!` generates whole methods from an identifier and a type.

## Example 2: Hygiene: a macro's variables don't leak

The macro's internal `tmp` did not clash with the caller's `tmp`, and the argument `tmp + 1` used the caller's variable: that is hygiene. The expression was also evaluated as a unit because `$x:expr` captures it whole. `count!` is a recursive macro that peels off one token tree per step.
