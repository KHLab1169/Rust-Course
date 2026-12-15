trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("{} with area {:.1}", self.name(), self.area())
    }
}

struct Circle(f64);
struct Square(f64);
struct Hexagon(f64);

impl Shape for Circle {
    fn name(&self) -> String { "circle".into() }
    fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 }
}
impl Shape for Square {
    fn name(&self) -> String { "square".into() }
    fn area(&self) -> f64 { self.0 * self.0 }
}
impl Shape for Hexagon {
    fn name(&self) -> String { "hexagon".into() }
    fn area(&self) -> f64 { 3.0 * 3f64.sqrt() / 2.0 * self.0 * self.0 }
}

fn main() {
    println!("{}", Circle(1.0).describe());
    println!("{}", Square(2.0).describe());
    println!("{}", Hexagon(1.0).describe());
}
