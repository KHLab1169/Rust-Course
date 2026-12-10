pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

#[derive(Debug, PartialEq)]
pub struct Pair<T> {
    pub a: T,
    pub b: T,
}

impl<T> Pair<T> {
    pub fn swap(self) -> Pair<T> {
        todo!()
    }
}

impl<T: PartialOrd + Copy> Pair<T> {
    pub fn max(&self) -> T {
        todo!()
    }
}
