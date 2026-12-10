# Destructure nested data

Given enum Shape { Circle { center: (i32, i32), r: u32 }, Line((i32, i32), (i32, i32)) }, write fn touches_origin(s: &Shape) -> bool using nested patterns: a circle centred at (0, 0), or a line with either end at (0, 0).

## Hints

- Shape::Circle { center: (0, 0), .. } => true
- Shape::Line((0, 0), _) | Shape::Line(_, (0, 0)) => true
- Everything else is false.

## Explanation

Matching on &Shape works without writing & in the patterns thanks to default binding modes, a convenience the book calls match ergonomics.

## Checklist

- Given enum Shape { Circle { center: (i32, i32), r: u32 }, Line((i32, i32), (i32, i32)) }, write fn touches_origin(s: &Shape) -> bool using nested patterns: a circle centred at (0, 0), or a line with either end at (0, 0)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
