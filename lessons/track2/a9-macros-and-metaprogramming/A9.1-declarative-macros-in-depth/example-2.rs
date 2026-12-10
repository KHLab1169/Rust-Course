macro_rules! point {
    ($x:expr, $y:expr) => { ($x, $y) };
}

fn main() {
    let p = point!(1, 2, 3);
    println!("{p:?}");
}