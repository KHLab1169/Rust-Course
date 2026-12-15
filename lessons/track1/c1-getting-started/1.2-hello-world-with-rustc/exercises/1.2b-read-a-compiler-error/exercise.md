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
- The fixed program compiles and prints what it did before
- Compile it and read the error, then fix it
- Write in your notes which line and column the compiler reported
