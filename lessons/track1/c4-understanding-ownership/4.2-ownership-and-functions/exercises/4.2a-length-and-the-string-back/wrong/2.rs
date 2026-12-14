fn calculate_length(s: String) -> (String, usize) {
    let s = String::from(s.trim()); // tidy it up first
    let length = s.len();
    (s, length)
}

fn main() {
    let s = String::from("ownership");
    let (s, len) = calculate_length(s);
    println!("'{s}' is {len} bytes long");
}
