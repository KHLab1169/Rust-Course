fn saturating(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

fn wrapping(a: u8, b: u8) -> u8 {
    ((a as u16 + b as u16) % 255) as u8 // round again after 255
}

fn main() {
    println!("saturating: {}", saturating(200, 100));
    println!("wrapping: {}", wrapping(200, 100));
    println!("when it fits: {}", saturating(200, 50));
}
