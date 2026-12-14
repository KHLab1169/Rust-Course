fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn describe(r: Option<i32>) -> String {
    match r {
        Some(n) => format!("result: {n}"),
        None => String::from("cannot divide by zero"),
    }
}

fn main() {
    println!("{}", describe(divide(10, 2)));
    println!("{}", describe(divide(1, 0)));
}
