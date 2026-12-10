# Practice: Generic helpers

Write a generic function largest and a generic struct Pair.

Specification:
- largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> returns the largest item, None for an empty slice. Ties return the first.
- pub struct Pair<T> { pub a: T, pub b: T } with swap(self) -> Pair<T> that returns the pair with a and b exchanged, and, only when T: PartialOrd + Copy, max(&self) -> T.

Examples:
- largest(&[3, 9, 2]) returns Some(9)
- largest(&['x', 'b']) returns Some('x')
- Pair { a: 1, b: 2 }.swap() is Pair { a: 2, b: 1 }

Edge cases: largest(&[] as &[i32]) returns None; floats work: largest(&[1.5, -2.0]) returns Some(1.5).

## Hints

- *items.first()? gives the first item or returns None for an empty slice.
- Comparing needs PartialOrd; copying the value out of the slice needs Copy.
- A second impl block with bounds adds max only for types that can be compared.

## Explanation

Generics let one function work for numbers, chars and floats, while the bounds say exactly what the code needs. An impl block with its own bounds adds methods only for the types that support them, so Pair<String> still has swap but no max.
