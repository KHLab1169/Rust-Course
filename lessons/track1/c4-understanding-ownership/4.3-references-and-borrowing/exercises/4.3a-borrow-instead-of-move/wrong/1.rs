#[allow(clippy::ptr_arg)]
fn calculate_length(s: &String) -> usize {
    s.trim().len()
}

fn main() {
    let s = String::from("borrowing");
    let len = calculate_length(&s);
    println!("'{s}' has {len} bytes");
}
