# Practice: Parse a point with let...else

Write parse_point(s) that reads text like "3,-4" into a pair of numbers, using let...else for the early exits.

Specification:
- Split on the first comma; spaces around each number are allowed.
- Return Some((x, y)) with two i32 values, or None if there is no comma or either part isn't a number.
- Use let ... else { return None; } for the split and for each number.

Examples:
- parse_point("3,-4") returns Some((3, -4))
- parse_point(" 10 , 20 ") returns Some((10, 20))
- parse_point("3;4") returns None

Edge cases: "1,2,3" returns None (the second part "2,3" isn't a number).

## Hints

- s.split_once(',') returns Some((before, after)) or None, so let Some((left, right)) = s.split_once(',') else { return None; }; leaves when there is no comma.
- let Ok(x) = left.trim().parse() else { return None; }; keeps the happy path unindented.
- parse() needs to know the type; the return type Option<(i32, i32)> tells it.

## Explanation

let...else keeps the main path flat: each line either binds a value or leaves the function. Using unwrap_or(0) instead would silently turn bad input into a point, which the tests catch. Clippy may suggest the ? operator for the first line; that is Chapter 9's shortcut for exactly this pattern.
