fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point { x: self.x, y: other.y }
    }
}

impl Point<f64, f64> {
    fn distance_from_origin(&self) -> f64 {   // only for f64 points
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    println!("{} {}", largest(&[34, 50, 25, 100, 65]), largest(&['y', 'm', 'a', 'q']));
    let p = Point { x: 3.0, y: 4.0 };
    println!("{}", p.distance_from_origin());
    println!("{:?}", Point { x: 5, y: 10.4 }.mixup(Point { x: "Hello", y: 'c' }));
}