#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn new(a: T, b: T) -> Self {
        todo!()
    }

    fn swap(self) -> Self {
        todo!()
    }
}

impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        todo!()
    }
}

fn main() {
    let p = Pair::new(3, 9);
    println!("{} {:?}", p.larger(), Pair::new("x", "y").swap());
}
