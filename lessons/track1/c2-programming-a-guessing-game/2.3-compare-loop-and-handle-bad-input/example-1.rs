use std::cmp::Ordering;
use std::io;

fn main() {
    let secret: u32 = 42; // the real game uses rand::random_range(1..=100)
    let mut tries = 0;
    loop {
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{:?} is not a number, try again", line.trim());
                continue;
            }
        };
        tries += 1;
        match guess.cmp(&secret) {
            Ordering::Less => println!("{guess}: too small!"),
            Ordering::Greater => println!("{guess}: too big!"),
            Ordering::Equal => {
                println!("{guess}: you win after {tries} tries!");
                break;
            }
        }
    }
}