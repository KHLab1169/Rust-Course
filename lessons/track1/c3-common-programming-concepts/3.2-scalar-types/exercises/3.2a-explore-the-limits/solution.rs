fn limits() -> String {
    format!(
        "i8: {} to {}\nu8: {} to {}\ni32: {} to {}\nu64: {} to {}",
        i8::MIN,
        i8::MAX,
        u8::MIN,
        u8::MAX,
        i32::MIN,
        i32::MAX,
        u64::MIN,
        u64::MAX
    )
}

fn main() {
    println!("{}", limits());
}