# A calculator table

Build a HashMap of operations from function pointers, using closures that capture nothing, then use it to evaluate (a, op, b) expressions.

Specification:
- fn ops() -> HashMap<&'static str, fn(f64, f64) -> f64> returns a table with "+", "-", "*" and "/".
- fn eval(a: f64, op: &str, b: f64) -> Option<f64> looks op up in the table and returns Some(the result), or None for an unknown operator.
- main evaluates a list of expressions and prints each result, or that the operator is unknown.

Examples:
- eval(6.0, "*", 7.0) is Some(42.0), and eval(2.0, "^", 3.0) is None.

Edge cases: "-" and "/" take a first: eval(1.0, "-", 4.0) is Some(-3.0) and eval(1.0, "/", 4.0) is Some(0.25).

## Hints

- Closures that capture nothing coerce to fn pointers: m.insert("+", |a, b| a + b);
- Give the map its type when you create it, so the closures know to become fn pointers.
- ops().get(op).map(|f| f(a, b)) handles unknown operators for you.

## Explanation

fn pointers are plain addresses, small and Copy, which makes them ideal for dispatch tables. A closure that captured a variable would need Box<dyn Fn> instead.
