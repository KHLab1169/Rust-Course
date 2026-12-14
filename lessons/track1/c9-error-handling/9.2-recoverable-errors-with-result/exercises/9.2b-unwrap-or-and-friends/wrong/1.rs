fn three_ways(s: &str) -> String {
    let a = s.parse::<i32>().unwrap_or(0);
    let b: i32 = s.parse().unwrap_or_default();
    match s.parse::<i32>() {
        Ok(n) => format!("{s}: {a} {b} ok {n}"),
        Err(e) => format!("{s}: {a} {b} error: {e:?}"),
    }
}

fn main() {
    for s in ["42", "x", "-7"] {
        println!("{}", three_ways(s));
    }
}
