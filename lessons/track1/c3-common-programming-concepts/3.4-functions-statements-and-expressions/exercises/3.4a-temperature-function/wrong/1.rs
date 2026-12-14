fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * (9 / 5) as f64 + 32.0
}

fn main() {
    for c in [0.0, 25.0, 37.0, 100.0] {
        println!("{c:>5.1} C = {:>5.1} F", celsius_to_fahrenheit(c));
    }
}
