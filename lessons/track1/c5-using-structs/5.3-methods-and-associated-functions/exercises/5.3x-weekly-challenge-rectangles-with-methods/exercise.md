# Weekly challenge: Rectangles with methods

This challenge mixes chapter 5: a struct, methods that borrow self, and an associated function.

Complete the Rect struct's impl block.

Specification:
- area() and perimeter() return u32.
- can_hold(&other) is true if other fits strictly inside (both sides smaller).
- Rect::square(size) builds a square.

Examples:
- Rect { width: 3, height: 4 }.area() is 12 and perimeter() is 14
- Rect::square(5).can_hold(&Rect { width: 4, height: 2 }) is true

Edge cases: a rectangle can't hold one of the same size.

## Hints

- Methods take &self and read fields with self.width.
- can_hold compares both sides with > and joins them with &&.
- An associated function has no self: Rect::square(size) returns Rect { width: size, height: size }.

## Explanation

Borrowing &self lets you call the methods as often as you like without giving the rectangle away. Associated functions like square are Rust's constructors: called on the type, not on a value.
