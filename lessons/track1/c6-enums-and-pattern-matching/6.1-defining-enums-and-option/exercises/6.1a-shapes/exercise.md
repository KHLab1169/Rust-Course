# Shapes

Create an enum Shape with Circle(f64) for the radius, Rectangle(f64, f64) and Triangle(f64, f64) for base and height. Add an area(&self) method and print the area of one of each.

## Hints

- Inside area, match self and handle each variant.
- A circle's area is std::f64::consts::PI * r * r.
- A triangle's area is base * height / 2.0.

## Explanation

If you add a new variant later, every match on Shape stops compiling until you handle it. That compiler-enforced completeness is one of the main reasons Rust programmers model their data with enums.

## Checklist

- Create an enum Shape with Circle(f64) for the radius, Rectangle(f64, f64) and Triangle(f64, f64) for base and height
- Add an area(&self) method and print the area of one of each
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
