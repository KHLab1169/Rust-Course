use std::mem::size_of;

struct Big {
    data: [u8; 100_000],
}

fn touch(mut b: Box<Big>) -> Box<Big> {
    b.data[0] = 42;
    b // moving a Box copies only a pointer
}

fn main() {
    println!("Big: {} bytes", size_of::<Big>());
    println!("Box<Big>: {} bytes", size_of::<Box<Big>>());
    let b = Box::new(Big { data: [0; 100_000] });
    let b = touch(b);
    println!("first byte {}, len {}", b.data[0], b.data.len());
}
