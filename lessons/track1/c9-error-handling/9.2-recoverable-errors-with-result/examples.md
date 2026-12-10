# Examples for 9.2

## Worked example: Reading a file, three ways

? returns the error from the current function early, converting it with From if needed, and gives you the Ok value otherwise. It only works in functions that return Result or Option. Box<dyn Error> means "any error type", which keeps main simple.

## Example 1: Reading a number from a file, three ways

The `match` version distinguishes a missing file (use a default) from a bad number and from other I/O errors. The `?` version is two straight lines: each failure returns early, converted into `Box<dyn Error>`, and the caller decides what to do. `main` itself returns a `Result`, so the setup writes can use `?` as well.

## Example 2: ? needs a function that returns Result

`?` returns the error early, but this `main` returns `()`, so there is nowhere to send it; the compiler explains and suggests changing the return type. Declaring `fn main() -> Result<(), Box<dyn std::error::Error>>` (and ending with `Ok(())`) makes it compile.
