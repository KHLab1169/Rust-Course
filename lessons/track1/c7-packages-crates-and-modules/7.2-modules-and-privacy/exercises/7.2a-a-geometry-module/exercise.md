# A geometry module

In one file, create mod geometry with pub fn circle_area(r: f64) -> f64 and a private helper square(x: f64) -> f64 that circle_area uses. Call circle_area from main and show that square cannot be called from main.

## Hints

- Items inside a module can use each other without pub.
- From main, the path is geometry::circle_area(2.0).
- Calling geometry::square from main gives error E0603, function is private.

## Explanation

Privacy is how a module hides its implementation details. You can change or remove square later without breaking any code outside geometry.

## Checklist

- In one file, create mod geometry with pub fn circle_area(r: f64) -> f64 and a private helper square(x: f64) -> f64 that circle_area uses
- Call circle_area from main and show that square cannot be called from main
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
