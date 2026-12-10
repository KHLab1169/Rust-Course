# if let and let...else

Use if let when you only care about one pattern, and let...else to pull a value out or leave the function early.

## Idea

Sometimes you care about just one pattern. Writing a full `match` with a `_ => ()` arm is noisy, so Rust offers **`if let`**: `if let Some(max) = config_max { println!("max is {max}"); }` runs the block only when the pattern matches, binding the value. An `else` branch handles everything else. It is the same pattern matching as `match`, minus the exhaustiveness check, a trade of thoroughness for brevity that suits "do something if present" cases.

**`let ... else`** (let-else) handles the opposite situation: you need a value to continue, and otherwise you want to leave. `let Some(user) = find_user(id) else { return Err("no such user"); };` binds `user` for the **rest of the function** (not just a block, unlike `if let`), and the `else` block must **diverge**: `return`, `break`, `continue` or panic. This keeps the "happy path" un-indented instead of nesting it inside `if let` blocks.

**`while let`** loops as long as a pattern matches, for example popping from a stack until it is empty: `while let Some(top) = stack.pop() { ... }`. Together with `match`, these four forms cover every situation: all cases (`match`), one case (`if let`), required value or leave (`let else`), and repeat while matching (`while let`).

## How

- `if let Pattern = value { ... } else { ... }` for one interesting case.
- `let Pattern = value else { return ...; };` to require a value; the binding lives on after it.
- The `else` of let-else must diverge: `return`, `break`, `continue`, `panic!`.
- `while let Some(x) = stack.pop() { ... }` loops until the pattern fails.
- Use `match` when several cases matter; the compiler checks it exhaustively.

## Common mistakes

**`if let` where several cases matter.** You lose exhaustiveness checking. Use `match`.

**Deeply nested `if let` blocks.** Use let-else to keep the happy path flat.

**Forgetting that `if let` bindings only live inside the block.** Use let-else when you need the value afterwards.

## Key points

- `if let` handles one pattern, with an optional `else`.
- `let ... else` requires a value or diverges; the binding lasts for the rest of the scope.
- `while let` repeats while a pattern matches.
- `match` remains the tool when every case matters.
