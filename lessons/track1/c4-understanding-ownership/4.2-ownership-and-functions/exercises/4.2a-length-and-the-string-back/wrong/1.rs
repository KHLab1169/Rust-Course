fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (String::from("ownership"), length)
}

fn main() {
    let s = String::from("ownership");
    let (s, len) = calculate_length(s);
    println!("'{s}' is {len} bytes long");
}
