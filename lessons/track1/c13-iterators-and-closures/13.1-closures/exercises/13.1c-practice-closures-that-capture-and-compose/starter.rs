pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}

pub fn compose(f: impl Fn(i32) -> i32, g: impl Fn(i32) -> i32) -> impl Fn(i32) -> i32 {
    move |x| todo!()
}

pub fn apply_n(f: impl Fn(i32) -> i32, x: i32, times: u32) -> i32 {
    todo!()
}
