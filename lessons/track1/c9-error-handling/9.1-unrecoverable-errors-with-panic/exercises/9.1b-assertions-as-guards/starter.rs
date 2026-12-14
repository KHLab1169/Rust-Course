fn percentage(part: u32, whole: u32) -> f64 {
    todo!()
}

fn main() {
    println!("{:.1}%", percentage(3, 8));
    println!("{:.1}%", percentage(1, 0)); // panics: whole must not be zero
}
