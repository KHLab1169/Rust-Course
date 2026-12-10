fn main() {
    let expected = 5;
    let value = Some(10);
    match value {
        Some(expected) => println!("matched, and `expected` is now {expected} (a new variable!)"),
        None => println!("none"),
    }
    match value {
        Some(n) if n == expected => println!("equal to {expected}"),
        Some(n) => println!("{n} is not {expected}: the guard compared properly"),
        None => println!("none"),
    }
}