trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        todo!()
    }
}

struct Circle(f64);
struct Square(f64);
struct Hexagon(f64);

impl Shape for Circle {
    fn name(&self) -> String { todo!() }
    fn area(&self) -> f64 { todo!() }
}
impl Shape for Square {
    fn name(&self) -> String { todo!() }
    fn area(&self) -> f64 { todo!() }
}
impl Shape for Hexagon {
    fn name(&self) -> String { todo!() }
    fn area(&self) -> f64 { todo!() }
}

fn main() {
    println!("{}", Circle(1.0).describe());
    println!("{}", Square(2.0).describe());
    println!("{}", Hexagon(1.0).describe());
}
