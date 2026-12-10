# Read the player's guess

Read a line from the keyboard with std::io::stdin, store it in a mutable String, and handle a possible failure with expect.

## Idea

The guessing game starts by reading what the player types. Input comes from **standard input**, reached through `std::io::stdin()`. Its `read_line` method appends the typed line, including the newline, to a `String` you provide. That string must be **mutable** (`let mut guess = String::new();`), because variables in Rust are immutable by default and `read_line` needs to change it.

The string is passed as `&mut guess`: a **mutable reference**. `read_line` borrows the string to write into it, without taking ownership, so you can still use `guess` afterwards. The `&mut` makes it explicit at the call site that the function will modify your variable, a theme you will see throughout Rust.

Reading can fail (the input might not be valid UTF-8, or the stream might be closed), so `read_line` returns a **`Result`**: either `Ok` with the number of bytes read, or `Err` with an error. Rust will not let you silently ignore it; the compiler warns about an unused `Result`. For now, `.expect("Failed to read line")` says "crash with this message if it failed"; later lessons handle errors gracefully. `use std::io;` at the top brings the module into scope so you can write `io::stdin()`.

## How

- `use std::io;` then `let mut guess = String::new();`.
- `io::stdin().read_line(&mut guess).expect("Failed to read line");`
- `read_line` appends, including the newline; `guess.trim()` removes it.
- Returns `Result<usize>`: the byte count on success.
- `let` is immutable; add `mut` only when the value must change.

## Common mistakes

**Forgetting that the newline is included.** Comparing `guess == "42"` fails. Trim first.

**Declaring the String without `mut`.** `read_line` needs to modify it.

**Ignoring the `Result`.** At least call `expect` with a clear message; later, handle the error.

## Key points

- `io::stdin().read_line(&mut s)` appends a line, newline included.
- Variables are immutable unless declared `mut`.
- `&mut` lends a value to be modified without giving it away.
- Fallible operations return `Result`; `expect` crashes with a message on error.
