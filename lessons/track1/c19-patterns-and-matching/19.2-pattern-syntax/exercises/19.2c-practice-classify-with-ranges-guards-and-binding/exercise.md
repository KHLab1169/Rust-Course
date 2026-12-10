# Practice: Classify with ranges, guards and bindings

Write classify(n) and describe_point(p) using pattern syntax.

Specification:
- classify(n: i32) returns "negative" below 0, "zero", "small N" for 1 to 9 (with the number, via an @ binding), "even teen" or "odd teen" for 13 to 19 (using a match guard), and "big" for everything else.
- describe_point((x, y): (i32, i32)) returns "origin", "on the x axis" (y is 0), "on the y axis" (x is 0), "on the diagonal" (x equals y), or "elsewhere".

Examples:
- classify(7) returns "small 7"
- classify(14) returns "even teen"
- describe_point((3, 3)) returns "on the diagonal"

Edge cases: 10, 11 and 12 are "big"; (0, 0) is the origin, not an axis.

## Hints

- Ranges in patterns are inclusive: 1..=9.
- name @ pattern binds the matched value to a name.
- Arms are tried in order, so put (0, 0) before the axis arms.

## Explanation

Ranges, @ bindings and guards let a single match express rules that would take a chain of ifs, and the compiler checks every i32 is covered. Arm order is part of the meaning, which the origin case shows.
