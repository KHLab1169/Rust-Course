#[allow(dead_code)]
struct S {
    a: u8,
    b: u64,
    c: u8,
}

// Your predictions, as plain numbers: (u8, u32), [u16; 5], Option<&i32>, Result<u32, u8>, S
fn predicted() -> [usize; 5] {
    todo!()
}

fn main() {
    println!("predicted: {:?}", predicted());
    let actual = [
        size_of::<(u8, u32)>(),
        size_of::<[u16; 5]>(),
        size_of::<Option<&i32>>(),
        size_of::<Result<u32, u8>>(),
        size_of::<S>(),
    ];
    println!("actual:    {actual:?}");
}
