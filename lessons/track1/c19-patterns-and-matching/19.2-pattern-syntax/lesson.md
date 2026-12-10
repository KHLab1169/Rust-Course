# Pattern syntax

Literals, named variables and shadowing, multiple patterns with |, ranges with ..=, destructuring structs, enums, nested values and references, ignoring with _ and .., match guards, and @ bindings.

## Idea

Pattern syntax is a small language of its own. **Literals** match exact values; **named variables** match anything and bind it (careful: a name in a `match` arm creates a new variable, **shadowing** any outer one with the same name; compare with an outer value using a guard instead). **`|`** combines alternatives (`1 | 2`), and **ranges** match spans of numbers or chars (`'a'..='j'`, `90..=100`).

**Destructuring** takes apart structs (`Point { x, y: 0 }` matches points on the x axis and binds `x`), enums including nested ones (`Message::ChangeColor(Color::Rgb(r, g, b))`), tuples and references. **Ignoring** parts: `_` ignores one value without binding it, `_name` binds but silences the unused warning, and `..` ignores the remaining fields or elements (`Point { x, .. }`, `(first, .., last)`).

Two extras complete the toolbox. A **match guard**, `if condition` after a pattern, adds a check the pattern alone cannot express (`Some(n) if n % 2 == 0`). An **`@` binding** tests a value against a pattern *and* binds it: `id @ 3..=7` matches the range and keeps the number in `id`. Combined, these let one `match` express rules that would otherwise take nested `if` statements.

## How

- Literals, variables (new bindings!), `|` alternatives, `a..=b` ranges.
- Destructure structs `S { a, b: 0 }`, enums, nested enums, tuples, references.
- Ignore: `_` (no binding), `_x` (binding, no warning), `..` (the rest).
- Guards: `pattern if cond =>`; compare to outer variables with guards.
- `name @ pattern` binds while testing.

## Common mistakes

**Expecting a variable name in a pattern to compare.** It binds a new variable; use a guard.

**`_x` when you mean `_`.** `_x` still binds (and can move a value); `_` does not.

**Long if-else chains on enum fields.** A match with destructuring and guards is clearer.

## Key points

- Literals, `|`, ranges and named bindings form the basics.
- Destructure structs, enums, tuples and references; ignore with `_` and `..`.
- Guards add conditions; `@` binds while testing.
- Names in patterns bind new variables, they do not compare.
