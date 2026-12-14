# Option arithmetic

Write divide(a, b), which returns None instead of dividing by zero, and describe(r), which turns its answer into a sentence.

Specification:
- divide(a: i32, b: i32) -> Option<i32> returns Some(a / b), or None when b is 0.
- describe(r: Option<i32>) -> String returns "result N" for Some(N), or "cannot divide by zero" for None.

Examples:
- divide(10, 2) returns Some(5), and describe(Some(5)) returns "result 5"
- divide(1, 0) returns None, and describe(None) returns "cannot divide by zero"

Edge cases: dividing zero is fine: divide(0, 5) is Some(0). Integer division rounds toward zero: divide(7, 2) is Some(3).

## Hints

- Check b == 0 first, and only divide in the else branch.
- In describe, match r with Some(n) => format!("result {n}") and None => ...
- String::from("...") turns the fixed text into a String.

## Explanation

Dividing by zero panics for integers, so divide checks first and says so in its type. describe must handle both cases, and the compiler won't let it forget None.
