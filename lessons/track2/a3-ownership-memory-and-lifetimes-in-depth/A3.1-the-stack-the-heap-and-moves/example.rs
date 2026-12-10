use std::mem::size_of;

#[allow(dead_code)]
enum Shape { Circle(f64), Rect(f64, f64) }

fn main() {
    println!("u8 {}  u64 {}  char {}", size_of::<u8>(), size_of::<u64>(), size_of::<char>());
    println!("&str {}  String {}  Vec<u8> {}", size_of::<&str>(), size_of::<String>(), size_of::<Vec<u8>>());
    println!("Box<u64> {}  Option<Box<u64>> {}", size_of::<Box<u64>>(), size_of::<Option<Box<u64>>>());
    println!("Shape {}  Option<u32> {}", size_of::<Shape>(), size_of::<Option<u32>>());
}