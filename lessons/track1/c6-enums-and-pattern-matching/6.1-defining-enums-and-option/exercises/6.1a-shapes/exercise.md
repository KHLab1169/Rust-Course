# Shapes

Write the area(&self) method for a Shape enum with circles, rectangles and triangles; main prints the area of one of each.

Specification:
- Shape is defined for you: Circle(f64) holds the radius, Rectangle(f64, f64) the width and height, and Triangle(f64, f64) the base and height.
- area returns the area as an f64.

Examples:
- Shape::Rectangle(2.0, 3.0).area() returns 6.0
- Shape::Triangle(4.0, 5.0).area() returns 10.0
- Shape::Circle(1.0).area() returns PI, about 3.14159

Edge cases: a circle of radius 0.0 has area 0.0.

## Hints

- match self with one arm per variant, binding the numbers: Shape::Circle(r) => ...
- The starter already brings PI into scope with use std::f64::consts::PI.
- A triangle is half its base times its height.

## Explanation

match on an enum must cover every variant, so adding a Square later would make the compiler point at area until it handles it. Inside the arms, r, w, h and b are references to the numbers in the shape, and arithmetic on them works as on plain numbers.
