# Option arithmetic

Write divide(a: i32, b: i32) -> Option<i32> that returns None when b is 0, then a function describe(r: Option<i32>) -> String that returns "result N" or "cannot divide by zero".

## Hints

- In divide, if b == 0 return None, otherwise Some(a / b).
- In describe, match r with Some(n) and None.
- format!("result {n}") builds the text.

## Explanation

Option also has helper methods such as map and unwrap_or that replace many matches, for example divide(10, 2).map(|n| n * 2). You will meet them in Chapter 13 once closures are introduced.

## Checklist

- Write divide(a: i32, b: i32) -> Option<i32> that returns None when b is 0
- A function describe(r: Option<i32>) -> String that returns "result N" or "cannot divide by zero"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
