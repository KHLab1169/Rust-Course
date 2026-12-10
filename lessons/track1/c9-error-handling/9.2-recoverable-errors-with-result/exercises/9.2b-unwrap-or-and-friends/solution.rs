fn main() {
    let inputs = ["42", "x", "-7"];
    for s in inputs {
        let a = s.parse::<i32>().unwrap_or(0);
        let b: i32 = s.parse().unwrap_or_default();
        match s.parse::<i32>() {
            Ok(n) => println!("{s}: {a} {b} ok {n}"),
            Err(e) => println!("{s}: {a} {b} error: {e}"),
        }
    }
}