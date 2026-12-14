# First of two

Write first_nonempty(a, b) that returns a unless it's empty, with lifetimes that say the result borrows from the inputs.

Specification:
- fn first_nonempty<'a>(a: &'a str, b: &'a str) -> &'a str returns a, or b when a is empty.
- main is written for you and uses the result while both strings are alive.

Examples:
- first_nonempty("first", "second") returns "first"
- first_nonempty("", "second") returns "second"

Edge cases: when both are empty, the result is "".

Then try it in main: move the println!("{r}") after the inner block, where inner has been dropped, read the error, and move it back. That part isn't graded.

## Hints

- The signature is given; the body is one if: if a.is_empty() { b } else { a }.
- Both inputs have the lifetime 'a, so the result is only valid while both are.
- The compiler error you'll see is E0597: inner doesn't live long enough.

## Explanation

The function could return either input, so the compiler needs to know the result lives no longer than the shorter-lived of the two: that's what giving both the same 'a says. Using r after inner is dropped is exactly the bug lifetimes prevent.
