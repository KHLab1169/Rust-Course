# Control flow

if and else, if as an expression in let, loop with a return value, loop labels, while, and for over arrays and ranges.

## Idea

Rust's control flow is built from expressions. **`if`/`else`** takes a condition that must be a `bool` (no truthiness: `if count` is an error; write `if count != 0`). Because `if` is an expression, both branches must produce the same type when its value is used: `let parity = if n % 2 == 0 { "even" } else { "odd" };`.

There are three loops. **`loop`** repeats forever until `break`, and `break value` makes the loop itself evaluate to that value, which is handy for retrying until something succeeds. **`while`** repeats while a condition holds. **`for`** iterates over anything iterable: arrays, ranges (`for i in 1..=10`), and later vectors, maps and iterator chains; it is the safest and most common loop, because it cannot go out of bounds. `.rev()` iterates backwards.

Nested loops can be **labelled**: `'outer: for ...` lets an inner `break 'outer;` or `continue 'outer;` jump out of or continue the outer loop directly, instead of juggling flag variables. Prefer `for` over `while` with an index counter: `while i < arr.len()` with manual indexing is slower (bounds checks on each access) and easier to get wrong.

## How

- `if cond { } else if other { } else { }`; conditions must be `bool`.
- `let x = if c { a } else { b };` both branches the same type.
- `loop { ... break value; }`; `while cond { }`; `for x in iterable { }`.
- Ranges: `0..n` exclusive, `1..=n` inclusive, `.rev()` backwards, `.step_by(2)`.
- Labels: `'outer: for ... { for ... { break 'outer; } }`.

## Common mistakes

**Using a number or Option as a condition.** Compare explicitly (`> 0`, `.is_some()`).

**`while i < len` with manual indexing.** Use `for` over the collection.

**Flag variables to escape nested loops.** Use a loop label.

## Key points

- `if` is an expression; conditions must be `bool`.
- `loop` can return a value with `break value`.
- `for` over ranges and collections is the safest loop; `while` for unknown counts.
- Labels let `break` and `continue` target an outer loop.
