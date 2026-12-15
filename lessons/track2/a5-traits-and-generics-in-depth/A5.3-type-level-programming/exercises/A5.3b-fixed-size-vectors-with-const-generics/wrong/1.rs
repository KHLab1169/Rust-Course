use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vector<const N: usize>([f64; N]);

impl<const N: usize> Vector<N> {
    fn dot(&self, o: &Self) -> f64 {
        self.0.iter().zip(o.0.iter()).map(|(a, b)| a + b).sum()
    }
}

impl<const N: usize> Add for Vector<N> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Vector(std::array::from_fn(|i| self.0[i] + rhs.0[i]))
    }
}

fn main() {
    let a = Vector([1.0, 2.0, 3.0]);
    let b = Vector([4.0, 5.0, 6.0]);
    println!("{:?} dot {}", a + b, a.dot(&b));
    // let c = Vector([1.0, 2.0]) + a; // error: expected `Vector<2>`, found `Vector<3>`
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math() {
        assert_eq!(Vector([1.0, 2.0]) + Vector([3.0, 4.0]), Vector([4.0, 6.0]));
        assert_eq!(Vector([1.0, 0.0]).dot(&Vector([0.0, 1.0])), 0.0);
    }
}
