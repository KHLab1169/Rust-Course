# A max! macro

Write a recursive macro max! that takes one or more expressions and returns the largest, so max!(3) and max!(3, 9, 2) both work.

Specification:
- max!(x) returns x.
- max!(x, rest...) returns the larger of x and max!(rest...): the macro calls itself.
- Each expression is evaluated exactly once, even if it has side effects.
- It works for any type that can be compared with >, such as numbers and &str.

Examples:
- max!(3) is 3, max!(3, 9, 2) is 9 and max!("pear", "apple") is "pear".

Edge cases: max!(-1) is -1. With equal values, either one may be returned.

## Hints

- One rule for a single expression returns it as it is: ($x:expr) => { $x };
- A second rule, ($x:expr, $($rest:expr),+), compares $x with max!($($rest),+).
- Bind each side with let inside a {{ ... }} block, so an expression with side effects runs once.

## Explanation

The let bindings stop an expression with side effects from being evaluated twice, a classic macro bug. Recursive rules are how many standard macros handle any number of arguments.
