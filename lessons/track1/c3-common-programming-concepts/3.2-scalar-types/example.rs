fn main() {
    let big: i64 = 9_000_000_000;      // underscores help readability
    let small: u8 = 255;                // u8 holds 0 to 255
    let hex = 0xff;
    let float = 2.0 * 3.5;               // f64 by default
    let quotient = -7 / 2;               // integer division truncates: -3
    let remainder = 7 % 3;
    let is_fun: bool = true;
    let heart = '❤';                     // char is a Unicode scalar value

    println!("{big} {small} {hex} {float} {quotient} {remainder} {is_fun} {heart}");
    println!("checked: {:?}", small.checked_add(1)); // None instead of overflow
    println!("wrapping: {}", small.wrapping_add(1)); // 0
}