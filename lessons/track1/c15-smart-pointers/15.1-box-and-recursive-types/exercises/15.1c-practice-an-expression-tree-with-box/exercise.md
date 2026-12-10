# Practice: An expression tree with Box

Write eval for a small expression language built from a recursive enum (an exercise from Google's Comprehensive Rust).

Specification:
- enum Expr { Num(f64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>), Mul(Box<Expr>, Box<Expr>), Div(Box<Expr>, Box<Expr>) } is given.
- eval(&Expr) -> Result<f64, String> computes the value.
- Dividing by zero returns Err("division by zero"); an error anywhere inside makes the whole result an error.

Examples:
- Add(Num(2), Mul(Num(3), Num(4))) evaluates to 14

Edge cases: Neg(Div(Num(1), Num(0))) is Err("division by zero").

## Hints

- Recursive types need Box: without it, Expr would have to contain itself and have infinite size.
- eval calls itself on the boxed sub-expressions; a &Box<Expr> works where &Expr is expected.
- ? passes an error from any sub-expression straight up.

## Explanation

Box gives the recursive enum a known size (a pointer) while the data lives on the heap. Recursion plus ? makes eval mirror the tree exactly: each variant is one line, and errors bubble up from any depth.
