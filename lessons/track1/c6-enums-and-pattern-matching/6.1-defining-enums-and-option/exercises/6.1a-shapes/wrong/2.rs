use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => 2.0 * PI * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(b, h) => b * h / 2.0,
        }
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Shape::Rectangle(2.0, 3.0), Shape::Triangle(4.0, 5.0)];
    for s in &shapes {
        println!("{:.2}", s.area());
    }
}
