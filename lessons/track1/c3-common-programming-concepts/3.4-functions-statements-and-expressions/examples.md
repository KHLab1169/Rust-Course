# Examples for 3.4

## Worked example: Expressions are values

A statement does something and gives no value (let x = 3;). An expression produces a value (x + 1). Adding a semicolon to the last line of a function turns it into a statement, and the compiler reports mismatched types because the function now returns () instead of u32.

## Example 1: Expressions everywhere

`celsius_to_f` returns its final expression. `grade` leaves early with `return` for invalid scores, otherwise its value is the `match`. The block assigned to `area` evaluates to its last line, and `if` produces a value directly. The array of letters is built by calling `grade` once for each score.

## Example 2: One semicolon too many

With the semicolon, `x * x;` is a statement and the function body evaluates to `()`, which does not match the promised `i32`. The compiler explains the mismatch and points at the semicolon, suggesting you remove it: one of the most common first-week errors.
