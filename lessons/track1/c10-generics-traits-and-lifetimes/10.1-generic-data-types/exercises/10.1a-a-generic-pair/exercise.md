# A generic Pair

Create struct Pair<T> { a: T, b: T } with new and a method swap(self) -> Pair<T>. Add a method larger(&self) -> &T that only exists when T: PartialOrd.

## Hints

- impl<T> Pair<T> { fn new(a: T, b: T) -> Self ... fn swap(self) -> Self ... }
- A second block impl<T: PartialOrd> Pair<T> holds larger.
- Return &self.a or &self.b depending on the comparison.

## Explanation

Conditional impl blocks let a type gain methods only when its contents support them. A Pair of values that cannot be compared still works, it just has no larger method.

## Checklist

- Create struct Pair<T> { a: T, b: T } with new and a method swap(self) -> Pair<T>
- Add a method larger(&self) -> &T that only exists when T: PartialOrd
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
