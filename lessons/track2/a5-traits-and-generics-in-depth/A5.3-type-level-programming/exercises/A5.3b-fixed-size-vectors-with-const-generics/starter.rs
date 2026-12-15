use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vector<const N: usize>([f64; N]);

impl<const N: usize> Vector<N> {
    fn dot(&self, o: &Self) -> f64 {
        todo!()
    }
}

impl<const N: usize> Add for Vector<N> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        todo!()
    }
}

fn main() {
    let a = Vector([1.0, 2.0, 3.0]);
    let b = Vector([4.0, 5.0, 6.0]);
    println!("{:?} dot {}", a + b, a.dot(&b));
    // let c = Vector([1.0, 2.0]) + a; // error: expected `Vector<2>`, found `Vector<3>`
}
