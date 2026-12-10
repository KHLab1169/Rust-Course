# Examples for 19.3

## Worked example: Slices, let chains and matches!

rest @ .. binds the middle or tail of a slice as a sub-slice. Let chains, stable since Rust 1.88 in the 2024 edition, replace deeply nested if let blocks. matches! turns a pattern into a bool.

## Example 1: Slices, let chains and matches!

The slice patterns read like a description of each shape, including a guard comparing the ends and `middle @ ..` capturing the rest. The recursive `sum` peels off the head each time. Command parsing matches word lists directly, and the let chain replaced two nested `if let`s: only Ada is active and has an email. `matches!` turned patterns into booleans.

## Example 2: Slice patterns must cover every length

Exhaustiveness checking applies to slice shapes too: the empty slice `[]` is not covered, and the compiler names it as the missing pattern. Adding `[] => (0, 0)` completes the match.
