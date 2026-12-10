# Practice: Function pointers in a table

Write a calculator that looks up operations in a table of function pointers.

Specification:
- operation(name: &str) -> Option<fn(i64, i64) -> i64> returns add, sub, mul or max for the names "add", "sub", "mul" and "max", None otherwise.
- apply_all(fs: &[fn(i64) -> i64], x: i64) -> Vec<i64> applies each function to x.
- calculate(name, a, b) -> Result<i64, String> uses operation, with Err("unknown operation: NAME").

Examples:
- operation("mul").unwrap()(6, 7) is 42
- apply_all(&[|x| x + 1, |x| x * x], 5) is [6, 25]

Edge cases: closures that capture nothing can be used as fn pointers; i64::max can be used directly.

## Hints

- fn(i64, i64) -> i64 is the type of a plain function; named functions and capture-free closures coerce to it.
- A small array of (name, function) pairs is a dispatch table; a type alias such as type BinOp = fn(i64, i64) -> i64; keeps it readable.
- find then map pulls the function out of the matching pair.

## Explanation

Function pointers are Copy and have no captured state, so a table of them is simple and fast, unlike Box<dyn Fn>. That makes them a natural fit for command tables, parsers and callbacks into C code.
