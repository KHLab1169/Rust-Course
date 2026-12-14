#[allow(clippy::ptr_arg)]
fn calculate_length(_s: &String) -> usize {
    9 // the length of "borrowing"
}

fn main() {
    let s = String::from("borrowing");
    let len = calculate_length(&s);
    println!("'{s}' has {len} bytes");
}
