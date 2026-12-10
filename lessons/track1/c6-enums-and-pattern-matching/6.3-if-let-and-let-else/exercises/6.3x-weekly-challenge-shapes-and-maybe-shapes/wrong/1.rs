use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Square(f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => PI * r * r,
        Shape::Rect(w, h) => w * h,
        Shape::Square(s) => s * 4.0,
    }
}

fn describe(maybe: Option<&Shape>) -> String {
    if let Some(shape) = maybe {
        format!("area {:.1}", area(shape))
    } else {
        String::from("no shape")
    }
}
