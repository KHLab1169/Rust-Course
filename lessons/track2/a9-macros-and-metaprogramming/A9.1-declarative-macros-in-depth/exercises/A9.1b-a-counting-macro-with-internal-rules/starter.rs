macro_rules! count {
    // Add an internal rule (@one $x:tt) and use it here.
    ($($x:tt),* $(,)?) => (0usize);
}

macro_rules! fixed_list {
    ($($x:expr),* $(,)?) => {{
        let arr: [i32; count!($($x),*)] = [$($x),*];
        arr
    }};
}

fn main() {
    const N: usize = count!(a, b, c, d);
    println!("{N}");
}
