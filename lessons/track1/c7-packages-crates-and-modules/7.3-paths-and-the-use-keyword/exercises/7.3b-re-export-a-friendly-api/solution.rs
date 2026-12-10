mod shapes {
    mod circle {
        pub fn area(r: f64) -> f64 {
            std::f64::consts::PI * r * r
        }
    }
    pub use circle::area as circle_area;
}

fn main() {
    println!("{:.3}", shapes::circle_area(1.0));
}