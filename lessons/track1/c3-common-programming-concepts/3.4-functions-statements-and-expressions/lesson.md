# Functions, statements and expressions

Define functions with typed parameters and return types, the difference between statements and expressions, returning the last expression, and comments.

## Idea

Functions are declared with `fn`, take **typed parameters** and declare a return type after an arrow: `fn area(width: f64, height: f64) -> f64`. Parameter types are always required (Rust does not infer them across function boundaries), which makes every function signature a precise contract. Names use snake_case.

Rust distinguishes **statements** from **expressions**. A statement performs an action and returns nothing: `let x = 5;` is a statement. An expression evaluates to a value: `5 + 1`, a function call, a block `{ ... }`, an `if`, a `match`. The key rule: a block's value is its **last expression**, written **without a semicolon**. Adding a semicolon turns it into a statement whose value is `()`.

So a function returns the value of its final expression: `fn square(x: i32) -> i32 { x * x }`. The `return` keyword exists for leaving early (`if n < 0 { return 0; }`), but the idiomatic style ends with a bare expression. This expression-oriented design is why `let y = if x > 0 { 1 } else { -1 };` and `let total = { let a = 2; a * 3 };` work: blocks and `if` produce values.

## How

- `fn name(p: Type, q: Type) -> Ret { ... }`; parameters always typed.
- The last expression without `;` is the return value.
- `return value;` for early exits.
- Blocks are expressions: `let v = { ...; expr };`.
- No return type means the function returns `()`.

## Common mistakes

**A semicolon after the final expression.** The function then returns `()`.

**Leaving out parameter types.** They are always required.

**Using `return` at the end of every function.** It works, but idiomatic Rust ends with a bare expression.

## Key points

- Functions have typed parameters and an explicit return type.
- Statements do things; expressions produce values.
- A block's value is its last expression without a semicolon.
- `return` is for early exits; blocks, `if` and `match` are expressions.
