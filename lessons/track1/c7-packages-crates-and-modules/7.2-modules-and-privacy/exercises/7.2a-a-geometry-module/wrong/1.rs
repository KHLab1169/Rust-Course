mod geometry {
    use std::f64::consts::PI;

    fn square(x: f64) -> f64 {
        x * x
    }

    pub fn circle_area(r: f64) -> f64 {
        2.0 * PI * r
    }
}

fn main() {
    println!("{:.2}", geometry::circle_area(2.0));
}
