macro_rules! square_twice {
    ($x:expr) => {{
        let tmp = $x * $x;                // `tmp` belongs to the macro
        tmp * tmp
    }};
}

macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

fn main() {
    let tmp = 3;
    let result = square_twice!(tmp + 1);
    println!("({tmp} + 1)^4 = {result}, and the caller's tmp is still {tmp}");
    println!("count!(a b c d) = {}", count!(a b c d));
}