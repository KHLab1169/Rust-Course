#[derive(Debug)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const K: usize> Matrix<R, K> {
    fn mul<const C: usize>(&self, other: &Matrix<K, C>) -> Matrix<R, C> {
        Matrix([[0; C]; R])
    }
}

fn main() {
    let a = Matrix([[1, 2, 3], [4, 5, 6]]);      // 2x3
    let b = Matrix([[1, 2, 3], [4, 5, 6]]);      // 2x3: inner dimensions 3 and 2 don't match
    println!("{:?}", a.mul(&b));
}