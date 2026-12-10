# Fixed-size vectors with const generics

Write struct Vector<const N: usize>([f64; N]) with dot(&self, other: &Self) -> f64 and implement Add for it. Show that adding a Vector<2> to a Vector<3> does not compile.

## Hints

- impl<const N: usize> std::ops::Add for Vector<N> { type Output = Self; ... }
- Use std::array::from_fn(|i| self.0[i] + rhs.0[i]) to build the result.
- dot sums the products of matching elements.

## Explanation

The dimension check happens at compile time, with no run-time length test at all. Graphics and linear-algebra crates such as glam and nalgebra use this to make dimension bugs impossible.

## Checklist

- Write struct Vector<const N: usize>([f64; N]) with dot(&self, other: &Self) -> f64 and implement Add for it
- Show that adding a Vector<2> to a Vector<3> does not compile
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
