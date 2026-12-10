# The match control flow construct

match arms and patterns, binding values from variants, matching on Option, exhaustiveness, and the catch-all patterns other and _.

## Idea

**`match`** compares a value against a series of **patterns** and runs the code of the first arm that matches. Each arm is `pattern => expression`, and the whole `match` is an expression, so it can produce a value. Patterns can be literal values, variable names, wildcards and, most powerfully, enum variants that **bind** the data inside them: `Coin::Quarter(state) => ...` gives you the `state` stored in that variant.

Matching is **exhaustive**: the compiler checks that every possible value is covered and refuses the program otherwise. For enums like `Option` this means you cannot forget the `None` case; for integers or strings, where listing every value is impossible, finish with a **catch-all**: a variable name (`other => ...`) if you need the value, or `_` if you do not. Arms are checked in order, so put specific patterns before general ones (a catch-all first would make the rest unreachable, and the compiler warns).

Arms can have multiple patterns with `|` (`1 | 2 => ...`), ranges (`1..=9`), and **guards**: extra conditions after `if` (`Some(n) if n < 0 => ...`). An arm's expression can be a block `{ ... }` for several lines. Matching on a reference (`match &value`) binds references, leaving the value usable afterwards.

## How

- `match value { pattern => expr, ... }`; first matching arm wins.
- Bind variant data: `Some(x) => ...`, `Shape::Circle { radius } => ...`.
- Exhaustive: cover every case, or end with `other =>` / `_ =>`.
- `|` for alternatives, `a..=b` for ranges, `if cond` guards.
- `match` is an expression: `let label = match n { ... };`.

## Common mistakes

**A catch-all arm first.** Every later arm becomes unreachable. Put specific patterns first.

**Using `_` when you will later add variants.** A wildcard silences the compiler's helpful "not covered" errors. Prefer listing variants for your own enums.

**Matching an owned value you still need.** Match on a reference (`match &value`).

## Key points

- `match` tries patterns in order and is an expression.
- Patterns bind data from enum variants.
- Matching is exhaustive: cover every case or use a catch-all.
- `|`, ranges, `@` bindings and `if` guards refine patterns.
