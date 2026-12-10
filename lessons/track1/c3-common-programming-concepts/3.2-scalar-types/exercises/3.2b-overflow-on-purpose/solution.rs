fn main() {
    let a: u8 = 200;
    let b: u8 = 100;
    println!("saturating: {}", a.saturating_add(b)); // stops at 255
    println!("wrapping: {}", a.wrapping_add(b)); // starts again after 255: 44
    println!("when it fits: {}", a.saturating_add(50)); // 250, nothing to clamp
}