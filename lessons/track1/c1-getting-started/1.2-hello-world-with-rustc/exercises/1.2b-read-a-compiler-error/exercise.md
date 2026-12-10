# Read a compiler error

Break your program on purpose by removing the closing quote of one string. Compile it, read the error, then fix it. Write in your notes which line and column the compiler reported.

## Hints

- Remove the last double quote from one println! line.
- Read the line that starts with error, then the arrow that shows the file, line and column.
- Put the quote back and compile again to confirm the fix.

## Explanation

Rust's compiler messages are unusually helpful, with arrows under the problem and often a suggested fix. Reading them carefully, top to bottom, is a skill you will use every day in Rust.

## Checklist

- Break your program on purpose by removing the closing quote of one string
- Compile it, read the error
- Fix it
- Write in your notes which line and column the compiler reported
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
