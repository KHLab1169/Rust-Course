# Examples for 1.2

## Worked example: Your first program

Every program starts in fn main. println! ends with an exclamation mark because it is a macro, not a function; the {} in the text is filled with the next value. Compile with rustc main.rs, then run ./main (or .\main.exe on Windows).

## Example 1: Formatting with println!

Names can go straight inside the braces, or values can follow the format string. Format specs control decimals, alignment and zero-padding, and `{:?}` shows the debug form, with quotes for strings. The last line went to standard error, which is where error messages belong.

## Example 2: The compiler checks format strings before running

The format string asks for two values but only one was given, and the program does not compile at all: `println!` is a macro, so this is checked at compile time and the error points at the exact placeholders. In many languages this mistake would only appear, or silently print garbage, at run time.

## Example 3: Asking the compiler about itself

`std::env::consts` and `std::mem::size_of` report which platform the program was built for. A `usize`, the type used for sizes and indexes, is 8 bytes on 64-bit systems. `cfg!(debug_assertions)` is true in a normal build; compiling with `rustc -O main.rs` (or `cargo build --release`) turns the debug checks off, so the last line would say false.
