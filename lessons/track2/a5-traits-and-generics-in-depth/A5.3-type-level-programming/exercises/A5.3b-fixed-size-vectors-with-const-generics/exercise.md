# Fixed-size vectors with const generics

Write struct Vector<const N: usize>([f64; N]) with a dot product and Add, so vectors of the same length add up and vectors of different lengths don't compile.

Specification:
- #[derive(Debug, Clone, Copy, PartialEq)] struct Vector<const N: usize>([f64; N]) is written for you.
- fn dot(&self, other: &Self) -> f64 returns the sum of the products of matching elements.
- impl<const N: usize> Add for Vector<N> adds matching elements and returns a Vector<N>.
- In main, add a comment with a Vector<2> + Vector<3> that doesn't compile, and the error.

Examples:
- Vector([1.0, 2.0]) + Vector([3.0, 4.0]) is Vector([4.0, 6.0]).
- Vector([1.0, 2.0, 3.0]).dot(&Vector([4.0, 5.0, 6.0])) is 32.0.

Edge cases: perpendicular vectors have a dot product of 0.0. Vector<0> works too: its dot product is 0.0.

## Hints

- impl<const N: usize> std::ops::Add for Vector<N> { type Output = Self; ... }
- Use std::array::from_fn(|i| self.0[i] + rhs.0[i]) to build the result.
- dot sums the products: zip the two arrays, multiply, sum.

## Explanation

The dimension check happens at compile time, with no run-time length test at all. Graphics and linear-algebra crates such as glam and nalgebra use this to make dimension bugs impossible.
