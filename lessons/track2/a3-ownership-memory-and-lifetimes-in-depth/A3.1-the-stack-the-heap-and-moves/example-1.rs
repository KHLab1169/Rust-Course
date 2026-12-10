use std::mem::size_of;

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
}

fn main() {
    println!("u8 {}, i32 {}, f64 {}, char {}, bool {}", size_of::<u8>(), size_of::<i32>(), size_of::<f64>(), size_of::<char>(), size_of::<bool>());
    println!("String {}, Vec<u64> {}, &str {}, &[u8] {}", size_of::<String>(), size_of::<Vec<u64>>(), size_of::<&str>(), size_of::<&[u8]>());
    println!("Box<u64> {}, &u64 {}, Option<Box<u64>> {}, Option<u64> {}", size_of::<Box<u64>>(), size_of::<&u64>(), size_of::<Option<Box<u64>>>(), size_of::<Option<u64>>());
    println!("Shape enum {} (largest variant + tag)", size_of::<Shape>());

    let big: Vec<u64> = (0..1_000_000).collect();
    let heap_before = big.as_ptr();
    let moved = big;                                   // copies 24 bytes, not 8 MB
    println!("heap buffer unchanged by the move: {}", heap_before == moved.as_ptr());
    let boxed = Box::new(moved);
    println!("boxing moves the 24-byte header to the heap; data still at the same place: {}", heap_before == boxed.as_ptr());
}