# Destructure nested data

Write touches_origin with nested patterns: it's true for a circle centred at (0, 0), or a line with either end at (0, 0).

Specification:
- enum Shape { Circle { center: (i32, i32), r: u32 }, Line((i32, i32), (i32, i32)) } is written for you.
- fn touches_origin(s: &Shape) -> bool returns true for a Circle whose center is (0, 0), whatever its radius, and for a Line with either end at (0, 0). Everything else is false.
- Use nested patterns, in a match or matches!, rather than comparing fields with ==.

Examples:
- touches_origin(&Shape::Line((0, 0), (9, 9))) is true, and touches_origin(&Shape::Circle { center: (0, 1), r: 1 }) is false.

Edge cases: a circle centred elsewhere is false even if it's big enough to cover (0, 0): only the centre counts.

## Hints

- Shape::Circle { center: (0, 0), .. } => true
- Shape::Line((0, 0), _) | Shape::Line(_, (0, 0)) => true
- matches!(s, pattern | pattern | pattern) is true when any of the patterns matches; everything else is false.

## Explanation

Matching on &Shape works without writing & in the patterns thanks to default binding modes, a convenience the book calls match ergonomics.
