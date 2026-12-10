# Examples for 3.5

## Worked example: Every kind of control flow

The condition in an if must be a bool; Rust never treats numbers as true or false. Both branches of an if used as a value must have the same type. Prefer for over while with an index, because for cannot go out of bounds.

## Example 1: loop with a value, labels, ranges

`break` with a value made the `loop` an expression that produced the answer. The labelled `break 'search` left both loops at once when the first even number was found. Ranges compose with `.rev()` and `.step_by()`, and `while` suits the Collatz sequence, where the number of steps is not known in advance.

## Example 2: Conditions must be bool

Rust has no "truthiness": an integer is not a condition, and the compiler says it expected `bool` and found an integer. Writing `if unread > 0` states the intent exactly, and removes a whole class of bugs from languages where 0, empty strings and null are silently false.
