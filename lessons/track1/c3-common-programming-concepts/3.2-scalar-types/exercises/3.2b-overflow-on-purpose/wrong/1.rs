fn saturating(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

fn wrapping(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

fn main() {
    println!("saturating: {}", saturating(200, 100));
    println!("wrapping: {}", wrapping(200, 100));
    println!("when it fits: {}", saturating(200, 50));
}
