#[allow(clippy::ptr_arg)] // &str comes in the slices lesson; this one practises &String
fn calculate_length(s: &String) -> usize {
    s.len()
}

fn main() {
    let s = String::from("borrowing");
    let len = calculate_length(&s);
    println!("'{s}' has {len} bytes");
}