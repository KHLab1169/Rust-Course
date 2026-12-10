# Examples for 19.2

## Worked example: The whole pattern toolbox

A match guard (if ...) adds a condition the pattern itself cannot express; the compiler does not count guarded arms toward exhaustiveness. @ binds a name while also testing the value against a pattern. .. ignores the rest of a struct or tuple, and _ ignores a single value without binding it.

## Example 1: The whole pattern toolbox

`classify` uses literals, alternatives, a guard that compares with the outer `lucky` value, an `@` binding on a range, and a catch-all. `describe` destructures struct variants with literal fields to tell vertical, horizontal and diagonal moves apart, adds a guard on `Write`, and reaches into a nested enum while ignoring parts with `_` and `..`.

## Example 2: A named variable in a pattern shadows, it doesn't compare

In the first `match`, `Some(expected)` did not compare with the outer `expected`; it created a new variable that matched anything and shadowed the outer one, which is a classic surprise. The second `match` uses a guard to compare against the outer value correctly.
