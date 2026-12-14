# A geometry module

Fill in mod geometry: a public circle_area(r) that uses a private helper square(x).

Specification:
- The module is laid out for you. square(x: f64) -> f64 returns x times x, and stays private: no pub.
- circle_area(r: f64) -> f64 is public and returns PI times the square of r, using square.
- main is written for you: it calls geometry::circle_area(2.0).

Examples:
- geometry::circle_area(1.0) returns PI, about 3.14159
- geometry::circle_area(2.0) returns about 12.566

Edge cases: circle_area(0.0) is 0.0.

Then try calling geometry::square(3.0) from main and read the error. That part isn't graded.

## Hints

- Items in a module are private unless marked pub; code inside the module can still use them.
- circle_area is one line: PI * square(r).
- The module already brings PI into scope with use std::f64::consts::PI.

## Explanation

Privacy lets a module keep helpers to itself: square is an implementation detail, and nothing outside geometry can come to depend on it. Calling it from main gives error E0603, "function square is private".
