# Structs, enums and matching review

Model a small domain with structs and enums, implement methods, and handle every case with match, as a check before the deeper modules.

## Idea

Structs and enums together model a domain precisely. **Structs** group fields that always exist together ("a product has a name and a price"). **Enums** model alternatives ("a payment is cash, card or gift card"), and each variant carries exactly the data that case needs, so impossible combinations (a card payment without a card number) cannot be represented. Recursive enums (with `Box`) model trees such as expressions, file systems or JSON values.

**`match`** handles every variant, and exhaustiveness checking makes enums safe to extend: add a variant and the compiler lists every `match` that must handle it. Methods in `impl` blocks keep behaviour next to the data, and returning `Result` from operations that can fail (division by zero, unknown variables) keeps the model honest.

The example builds a tiny **expression evaluator**: `Expr` is an enum with number, variable and operation variants; evaluation is a recursive `match`. It is a classic exercise because it combines recursion, Box, pattern matching with nested destructuring, error handling and `Display` in under fifty lines.

## How

- Struct for "all of these"; enum for "one of these", with per-variant data.
- Recursive enums need `Box` (or `Vec`, `Rc`) for indirection.
- `match` exhaustively; avoid `_` on your own enums so new variants are flagged.
- Methods return `Result` for failures; implement `Display` for user output.
- Make illegal states unrepresentable.

## Common mistakes

**Structs full of optional fields for "kinds".** Use an enum with per-variant data.

**`_ =>` on your own enums.** You lose the compiler's help when variants are added.

**Panicking in evaluation code.** Return a typed error.

## Key points

- Structs for "and", enums for "or"; make illegal states unrepresentable.
- Recursive enums use Box.
- Exhaustive matches turn new variants into compiler checklists.
- Return typed errors; implement Display for output.
