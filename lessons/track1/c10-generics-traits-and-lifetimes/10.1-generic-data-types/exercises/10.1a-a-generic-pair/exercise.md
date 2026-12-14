# A generic pair

Fill in a generic Pair<T>: new, swap(self), and larger(&self), which only exists when the values can be compared.

Specification:
- struct Pair<T> { a: T, b: T } is given; it derives Debug and PartialEq.
- Pair::new(a, b) builds a pair, and swap(self) returns the pair with a and b exchanged.
- larger(&self) -> &T returns a reference to the larger value, or to a if they're equal. It's in a separate impl<T: PartialOrd> block.

Examples:
- Pair::new(3, 9).larger() returns &9
- Pair::new("x", "y").swap() returns Pair::new("y", "x")

Edge cases: when both values are equal, larger returns a.

## Hints

- new is Pair { a, b }: field init shorthand.
- swap takes self, so it can move the values out: Pair { a: self.b, b: self.a }.
- In larger, compare with >= so that equal values return &self.a.

## Explanation

The second impl block has the bound T: PartialOrd, so larger only exists for pairs whose values can be compared: Pair::new(3, 9).larger() works, but a pair of a type without an order simply has no larger method. new and swap work for any T.
