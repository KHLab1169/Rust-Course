macro_rules! count {
    (@one $x:tt) => (1usize);
    ($($x:tt),* $(,)?) => (1usize $(+ count!(@one $x))*);
}

macro_rules! fixed_list {
    ($($x:expr),* $(,)?) => {{
        let arr: [i32; count!($($x),*)] = [$($x),*];
        arr
    }};
}

fn main() {
    const N: usize = count!(a, b, c, d);
    let list = fixed_list![10, 20, 30];
    println!("{N} {} {:?}", list.len(), list);
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts() {
        assert_eq!(count!(), 0);
        assert_eq!(count!(x, y), 2);
    }
}
