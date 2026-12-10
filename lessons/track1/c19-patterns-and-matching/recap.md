# Recap: Patterns and matching

## Summary

- Patterns appear in match, if let, while let, let...else, for, let and function parameters.
- Refutable patterns can fail; irrefutable ones always match and are required by let, for and parameters.
- Literals, ranges, | alternatives, destructuring of structs, enums, tuples, references and slices all work as patterns.
- _ ignores one value, .. ignores the rest, a guard adds a condition, and @ binds while testing.
- Let chains combine several let and boolean conditions in one if, and matches! gives a bool.

## Functions

| Call | What it does |
| --- | --- |
| 1 \| 2 | Match either pattern. |
| 1..=5 | Match an inclusive range. |
| Point { x, .. } | Destructure a struct, ignoring other fields. |
| x if x > 0 | A match guard. |
| id @ 3..=7 | Bind a value while testing it. |
| [first, .., last] / [head, tail @ ..] | Slice patterns. |
| if let A = a && let B = b && cond | A let chain. |
| matches!(v, pattern) | Test a pattern as a bool. |

## Next

Chapter 20 covers advanced features you will meet in libraries, unsafe code, advanced traits and types, and macros.
