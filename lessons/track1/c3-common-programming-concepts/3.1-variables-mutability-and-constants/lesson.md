# Variables, mutability and constants

Immutable variables by default, mut, constants with const, and shadowing to reuse a name for a new value or type.

## Idea

In Rust, variables are **immutable by default**: `let x = 5;` binds a value that cannot change. Trying to assign `x = 6;` is a compile error. This is deliberate: when values cannot change unexpectedly, code is easier to reason about, especially with threads. When a value must change, say so with `mut`: `let mut count = 0;`. Reading `mut` in code tells you exactly which values move.

**Constants** (`const MAX_POINTS: u32 = 100_000;`) are always immutable, must have a type annotation, can be declared in any scope including globally, and must be set to a value computable at compile time. They are named in UPPER_SNAKE_CASE. Underscores in numbers are only for readability.

**Shadowing** declares a new variable with the same name as an old one: `let spaces = "   "; let spaces = spaces.len();`. The second `let` creates a new binding (even of a different type) and the old one is hidden. That is different from `mut`: shadowing makes a new variable each time and the result is still immutable, which is handy for transforming a value step by step (trim, then parse) without inventing names like `spaces_str` and `spaces_num`. Shadowing inside an inner block ends when the block ends.

## How

- `let x = 5;` immutable; `let mut x = 5;` mutable.
- `const NAME: Type = value;` for compile-time constants, any scope.
- `static` for a single global location (rarely needed; mutable statics need `unsafe`).
- Shadow with another `let` to transform a value or change its type.
- Shadowing in a block lasts until the block's closing brace.

## Common mistakes

**Adding `mut` everywhere by habit.** Then nothing tells readers what changes. Use it only when needed (the compiler warns about unnecessary `mut`).

**Confusing shadowing with mutation.** Shadowing creates a new variable; the old value is not changed.

**Constants without a type.** `const` always needs an explicit type.

## Key points

- Variables are immutable by default; `mut` marks the ones that change.
- `const` values are computed at compile time, typed and named in capitals.
- Shadowing reuses a name for a new value, possibly of a new type.
- Shadowing in a block ends with the block.
