# Re-export a friendly API

Create mod shapes with an inner mod circle containing pub fn area(r: f64) -> f64. Use pub use so main can call shapes::circle_area(1.0).

## Hints

- Inside shapes, write pub use circle::area as circle_area;
- The inner module itself can stay private (mod circle without pub).
- The re-export makes the function reachable under the new path.

## Explanation

Re-exports let a library keep its internal file layout private while offering a short, stable public path. The standard library does this everywhere, for example std::io::Result is defined deeper inside.

## Checklist

- Create mod shapes with an inner mod circle containing pub fn area(r: f64) -> f64
- Use pub use so main can call shapes::circle_area(1.0)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
