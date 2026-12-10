use std::mem::size_of;

#[allow(dead_code)]
struct S { a: u8, b: u64, c: u8 }

fn main() {
    println!("(u8, u32): {}", size_of::<(u8, u32)>());           // 8: padding after u8
    println!("[u16; 5]: {}", size_of::<[u16; 5]>());             // 10
    println!("Option<&i32>: {}", size_of::<Option<&i32>>());     // 8: niche
    println!("Result<u32, u8>: {}", size_of::<Result<u32, u8>>()); // 8
    println!("S: {}", size_of::<S>());                           // 16: fields reordered
}