use std::mem::size_of;

struct Big {
    data: Box<[u8]>,
}

fn touch(mut b: Box<Big>) -> Box<Big> {
    b.data[0] = 42;
    b // moving a Box copies only a pointer
}

fn main() {
    println!("array: {} bytes", size_of::<[u8; 1_000_000]>());
    println!("Box<[u8; 1_000_000]>: {} bytes", size_of::<Box<[u8; 1_000_000]>>());
    let b = Box::new(Big { data: vec![0u8; 1_000_000].into_boxed_slice() });
    let b = touch(b);
    println!("first byte {}, len {}", b.data[0], b.data.len());
}