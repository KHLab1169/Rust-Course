# Examples for 19.1

## Worked example: Patterns everywhere

A pattern that can fail to match, such as Some(x), is refutable; one that always matches, such as a plain name or a tuple of names, is irrefutable. let, for and parameters need irrefutable patterns, since there is nothing sensible to do on failure.

## Example 1: Patterns everywhere

The same pattern syntax destructured a tuple and a struct in `let`, unpacked a reference to a tuple in a function parameter, split `enumerate`'s pairs in a `for` loop, drove a `while let` loop, and unpacked tuples in a closure. let-else accepted a refutable pattern because it says what to do when it fails.

## Example 2: let needs an irrefutable pattern

`Some(name)` does not cover `None`, so a plain `let` cannot use it: the compiler says the pattern is refutable and suggests `if let` or `let ... else`. Requiring irrefutable patterns in `let` is what guarantees that every variable is initialised.
