use std::fmt::Display;

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T: Display> Point<T> {
    fn describe(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    println!("{} {} {:?}", largest(&[34, 50, 25, 100, 65]), largest(&[1.5, -2.0, 0.25]), largest(&['y', 'm', 'a', 'q']));
    println!("{}", largest(&["pear", "apple", "zucchini"]));
    let ints = Point { x: 5, y: 10 };
    let floats = Point { x: 3.0, y: 4.0 };
    println!("{} {} distance {}", ints.describe(), floats.describe(), floats.distance_from_origin());
}