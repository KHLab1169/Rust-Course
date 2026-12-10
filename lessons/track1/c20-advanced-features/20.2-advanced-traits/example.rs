use std::fmt;
use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

trait OutlinePrint: fmt::Display {      // supertrait: requires Display
    fn outline_print(&self) {
        let s = self.to_string();
        println!("{}", "*".repeat(s.len() + 4));
        println!("* {s} *");
        println!("{}", "*".repeat(s.len() + 4));
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "({}, {})", self.x, self.y) }
}
impl OutlinePrint for Point {}

struct Wrapper(Vec<String>);           // newtype around an outside type
impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "[{}]", self.0.join(", ")) }
}

trait Pilot { fn fly(&self) -> &'static str; }
struct Human;
impl Pilot for Human { fn fly(&self) -> &'static str { "This is your captain speaking." } }
impl Human { fn fly(&self) -> &'static str { "*waving arms furiously*" } }

fn main() {
    let p = Point { x: 1, y: 0 } + Point { x: 2, y: 3 };
    p.outline_print();
    println!("{}", Wrapper(vec!["hello".into(), "world".into()]));
    let h = Human;
    println!("{} / {}", h.fly(), Pilot::fly(&h));
}