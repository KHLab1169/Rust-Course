# Weekly challenge: Shapes and maybe-shapes

This challenge mixes chapter 6: an enum with data, match, Option and if let.

Specification:
- area(&shape) returns the area as f64: a Circle(r) is PI * r * r (use std::f64::consts::PI), a Rect(w, h) is w * h, a Square(s) is s * s.
- describe(maybe) takes an Option<&Shape>: for Some, return "area 12.0" with one decimal ({:.1}); for None, return "no shape".

Examples:
- area(&Shape::Rect(3.0, 4.0)) is 12.0
- describe(Some(&Shape::Circle(1.0))) is "area 3.1"
- describe(None) is "no shape"

## Hints

- match on shape with one arm per variant; the arm binds the data, like Shape::Rect(w, h).
- match must cover every variant, which is how Rust stops you forgetting Square.
- In describe, if let Some(shape) = maybe { ... } else { ... } handles both cases.

## Explanation

Putting the data inside the enum variants means a Rect can't exist without its two sides. match checks every variant is handled; if let is the short form when you only care about one pattern.
