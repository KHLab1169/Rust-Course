# A calculator table

Build a HashMap<&str, fn(f64, f64) -> f64> of operations (+, -, *, /) using function pointers and closures that capture nothing, then evaluate a list of (a, op, b) expressions.

## Hints

- Closures that capture nothing coerce to fn pointers.
- ops.insert("+", |a, b| a + b);
- Look up each op with ops.get(op) and handle unknown operators.

## Explanation

fn pointers are plain addresses, small and Copy, which makes them ideal for dispatch tables. A closure that captured a variable would need Box<dyn Fn> instead.

## Checklist

- Build a HashMap<&str, fn(f64, f64) -> f64> of operations (+, -, *, /) using function pointers and closures that capture nothing
- Evaluate a list of (a, op, b) expressions
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
