pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[derive(Debug, PartialEq)]
pub struct Pair<T> {
    pub a: T,
    pub b: T,
}

impl<T> Pair<T> {
    pub fn swap(self) -> Pair<T> {
        Pair { a: self.a, b: self.b }
    }
}

impl<T: PartialOrd + Copy> Pair<T> {
    pub fn max(&self) -> T {
        if self.b > self.a { self.b } else { self.a }
    }
}
