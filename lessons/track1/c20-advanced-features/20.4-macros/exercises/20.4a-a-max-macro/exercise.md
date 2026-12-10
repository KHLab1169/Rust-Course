# A max! macro

Write a macro max! that takes one or more expressions and returns the largest, so max!(3), max!(3, 9, 2) all work. Use recursion in the macro.

## Hints

- One rule for a single expression returns it as is.
- A second rule ($x:expr, $($rest:expr),+) compares $x with max!($($rest),+).
- Use a let binding inside so each expression is evaluated once.

## Explanation

The let bindings stop an expression with side effects from being evaluated twice, a classic macro bug. Recursive rules are how many standard macros handle any number of arguments.

## Checklist

- Write a macro max! that takes one or more expressions and returns the largest, so max!(3), max!(3, 9, 2) all work
- Use recursion in the macro
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
