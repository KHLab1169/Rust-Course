fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c + 32.0) * 9.0 / 5.0
}

fn main() {
    for c in [0.0, 25.0, 37.0, 100.0] {
        println!("{c:>5.1} C = {:>5.1} F", celsius_to_fahrenheit(c));
    }
}
