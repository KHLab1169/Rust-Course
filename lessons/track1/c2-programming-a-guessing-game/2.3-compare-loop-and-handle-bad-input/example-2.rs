use std::cmp::Ordering;

fn main() {
    let guess = 50;
    let secret = 42;
    match guess.cmp(&secret) {
        Ordering::Less => println!("too small"),
        Ordering::Greater => println!("too big"),
    }
}