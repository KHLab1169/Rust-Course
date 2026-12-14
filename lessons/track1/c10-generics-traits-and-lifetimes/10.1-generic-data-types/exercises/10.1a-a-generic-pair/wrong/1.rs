#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn new(a: T, b: T) -> Self {
        Pair { a, b }
    }

    fn swap(self) -> Self {
        Pair { a: self.b, b: self.a }
    }
}

impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        if self.a <= self.b {
            &self.a
        } else {
            &self.b
        }
    }
}

fn main() {
    let p = Pair::new(3, 9);
    println!("{} {:?}", p.larger(), Pair::new("x", "y").swap());
}
