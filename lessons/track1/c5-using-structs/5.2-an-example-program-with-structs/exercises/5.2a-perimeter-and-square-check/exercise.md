# Perimeter and square check

Add functions perimeter(r: &Rectangle) -> u32 and is_square(r: &Rectangle) -> bool, and print both for a 10 by 10 and a 3 by 7 rectangle.

## Hints

- The perimeter is 2 * (width + height).
- is_square compares width and height with ==.
- Pass references so main can keep using the rectangles.

## Explanation

Free functions taking &Rectangle work, but they are scattered. The next lesson moves them into an impl block so they read as r.perimeter() and r.is_square().

## Checklist

- Add functions perimeter(r: &Rectangle) -> u32 and is_square(r: &Rectangle) -> bool, and print both for a 10 by 10 and a 3 by 7 rectangle
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
