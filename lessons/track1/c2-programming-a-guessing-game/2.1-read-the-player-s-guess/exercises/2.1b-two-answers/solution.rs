use std::io;

fn main() {
    let mut first = String::new();
    let mut last = String::new();

    println!("First name?");
    io::stdin().read_line(&mut first).expect("Failed to read line");
    println!("Last name?");
    io::stdin().read_line(&mut last).expect("Failed to read line");

    println!("Full name: {} {}", first.trim(), last.trim());
}