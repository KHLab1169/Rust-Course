# Practice: Traits with default methods

Write a trait Shape with a default method, and implement it for two types.

Specification:
- trait Shape has fn area(&self) -> f64, fn name(&self) -> String, and a default method describe(&self) -> String that returns "NAME with area A" with A rounded to 2 decimals, such as "circle with area 3.14".
- Circle { radius: f64 } and Square { side: f64 } implement Shape (names "circle" and "square"); neither overrides describe.
- total_area(a: &impl Shape, b: &impl Shape) -> f64 adds up the areas of any two shapes.

Examples:
- Circle { radius: 1.0 }.describe() returns "circle with area 3.14"
- Square { side: 2.0 }.describe() returns "square with area 4.00"

Edge cases: the two shapes can be the same kind, or the same value twice.

## Hints

- A default method has a body in the trait and can call the trait's other methods.
- {:.2} formats a float with two decimals.
- Each impl Shape for ... block only needs area and name.

## Explanation

The default describe is written once, and every shape gets it for free just by implementing the two required methods. Each parameter of total_area is its own impl Shape, so a and b can be different shape types.
