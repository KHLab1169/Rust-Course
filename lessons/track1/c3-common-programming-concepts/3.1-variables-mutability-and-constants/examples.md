# Examples for 3.1

## Worked example: let, mut, const and shadowing

Immutability by default makes code easier to reason about, because a value cannot change behind your back. Constants must have a type and a value known at compile time. Shadowing creates a brand new variable, which is why it can change the type, while mut only lets you change the value.

## Example 1: mut, const and shadowing side by side

`total` changes, so it is `mut`; the constant is computed at compile time. Shadowing turned `input` from padded text into trimmed text into a number without new names. The inner `x` existed only inside its block, so the outer `x` is still 5 afterwards.

## Example 2: Assigning twice to an immutable variable

The compiler rejects the second assignment and points at both the first binding and the attempted change, suggesting `let mut speed`. Mistakes where a value changes unexpectedly simply cannot happen to immutable variables.
