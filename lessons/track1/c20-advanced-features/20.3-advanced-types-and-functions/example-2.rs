fn make_op(kind: &str, n: i32) -> impl Fn(i32) -> i32 {
    if kind == "add" {
        move |x| x + n
    } else {
        move |x| x * n
    }
}

fn main() {
    println!("{}", make_op("add", 10)(1));
}