fn limits() -> String {
    format!(
        "i8: {} to {}\nu8: {} to {}\ni32: {} to {}\nu64: {} to {}",
        -128,
        127,
        0,
        255,
        -2147483647,
        2147483647,
        0,
        u64::MAX
    )
}

fn main() {
    println!("{}", limits());
}
