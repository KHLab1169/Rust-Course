# Compare, loop and handle bad input

Turn text into a number with parse, compare with match and Ordering, repeat with loop, stop with break, and skip invalid input instead of crashing.

## Idea

To compare the guess with the secret, the text must become a number. `guess.trim().parse::<u32>()` (or `let guess: u32 = guess.trim().parse()...`) converts it, and returns a `Result`, because "abc" is not a number. The type annotation tells `parse` what to produce; Rust infers types almost everywhere, but here there is nothing else to infer from.

`guess.cmp(&secret)` compares two values and returns an `Ordering`, an enum with three variants: `Less`, `Greater` and `Equal`. A **`match`** expression handles each one in its own **arm**, and the compiler checks that every variant is covered, so you cannot forget a case.

The game repeats with **`loop`**, an infinite loop that you leave with **`break`** when the guess is right. Bad input should not crash the game: instead of `expect`, match on the `Result` from `parse`. `Ok(num) => num` uses the number; `Err(_) => continue` skips to the next round (the underscore is a catch-all that ignores the error's details). This shift, from crashing on errors to handling them, is the heart of idiomatic Rust.

## How

- `let guess: u32 = match guess.trim().parse() { Ok(n) => n, Err(_) => continue };`
- `use std::cmp::Ordering;` then `match guess.cmp(&secret) { Ordering::Less => ..., ... }`.
- `loop { ... }` repeats; `break` leaves; `continue` starts the next pass.
- `match` must cover every case; `_` matches anything.
- Shadowing: reuse the name `guess` for the number.
- The practice for this lesson uses one more tool, covered fully in lesson 3.5: `if guess > 100 { ... }` runs the block only when the condition is true, and `||` means "or", so `if guess < 1 || guess > 100 { continue; }` skips numbers outside the game.

## Common mistakes

**Parsing without trimming.** The newline makes `"42\n".parse()` fail. Trim first.

**Using `expect` on user input.** One typo crashes the game. Match on the Result.

**Forgetting `break`.** The game never ends after a correct guess.

## Key points

- `parse` converts text to numbers and returns a Result; annotate the target type.
- `cmp` gives an `Ordering`; `match` handles each variant, checked for completeness.
- `loop`, `break` and `continue` control repetition.
- Handle bad input with `match` instead of crashing.
