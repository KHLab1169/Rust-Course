# The semicolon bug

Write fn double(n: i32) -> i32 { n * 2; } and read the error. Fix it, and in your notes explain what the compiler's help message suggested.

## Hints

- Compile it and look for error[E0308] mismatched types.
- The help line suggests removing the semicolon.
- The fixed body is n * 2 with no semicolon.

## Explanation

The semicolon turns the expression into a statement, so the body produces the unit value () instead of an i32. This is the single most common beginner error in Rust, and the compiler always points to the fix.

## Checklist

- Write fn double(n: i32) -> i32 { n * 2; } and read the error
- Fix it, and in your notes explain what the compiler's help message suggested
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
