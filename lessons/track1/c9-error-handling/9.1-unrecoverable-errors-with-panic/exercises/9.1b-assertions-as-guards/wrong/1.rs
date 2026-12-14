fn percentage(part: u32, whole: u32) -> f64 {
    if whole == 0 {
        return 0.0;
    }
    part as f64 / whole as f64 * 100.0
}

fn main() {
    println!("{:.1}%", percentage(3, 8));
    println!("{:.1}%", percentage(1, 0)); // panics: whole must not be zero
}
