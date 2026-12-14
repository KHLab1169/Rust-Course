# Perimeter and square check

Write perimeter(r) and is_square(r) for the Rectangle struct; main prints both for a 10 by 10 and a 3 by 7 rectangle.

Specification:
- Rectangle is defined for you, with width and height as u32.
- perimeter(r: &Rectangle) returns the distance all the way round, as a u32.
- is_square(r: &Rectangle) returns true when the width and height are equal.

Examples:
- For a 3 by 7 rectangle, perimeter returns 20 and is_square returns false.
- For a 10 by 10 rectangle, perimeter returns 40 and is_square returns true.

Edge cases: a 0 by 0 rectangle has perimeter 0, and is a square.

## Hints

- Both functions borrow the rectangle: they only read it.
- The perimeter is two widths and two heights: 2 * (r.width + r.height).
- is_square is one comparison; its value is the bool to return.

## Explanation

Taking &Rectangle means main keeps its rectangles and can pass the same one to both functions. Lesson 5.3 turns these functions into methods, so you can write r.perimeter() instead.
