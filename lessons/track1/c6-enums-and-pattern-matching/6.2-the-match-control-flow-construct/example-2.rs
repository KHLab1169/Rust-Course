fn label(n: Option<u32>) -> String {
    match n {
        Some(0) => "zero".to_string(),
        Some(x) => format!("{x}"),
    }
}

fn main() {
    println!("{}", label(Some(3)));
}