use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {                                   // Rhs defaults to Self
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl Mul<i32> for Point {                              // a different right-hand side
    type Output = Point;
    fn mul(self, k: i32) -> Point {
        Point { x: self.x * k, y: self.y * k }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

trait OutlinePrint: fmt::Display {                     // supertrait: requires Display
    fn outline(&self) -> String {
        let s = self.to_string();
        let bar = "*".repeat(s.len() + 4);
        format!("{bar}\n* {s} *\n{bar}")
    }
}

impl OutlinePrint for Point {}

struct Csv(Vec<String>);                                // newtype: Display for a Vec, legally

impl fmt::Display for Csv {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

#[derive(Debug, Clone, Copy)]
struct Meters(f64);
#[derive(Debug, Clone, Copy)]
struct Millimeters(f64);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, m: Meters) -> Millimeters {
        Millimeters(self.0 + m.0 * 1000.0)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 } + Point { x: 3, y: 4 };
    println!("{p} and doubled {}", p * 2);
    println!("{}", p.outline());
    println!("{}", Csv(vec!["tea".into(), "cake".into(), "scone".into()]));
    println!("{:?}", Millimeters(250.0) + Meters(1.5));
}