use std::cmp::Ordering;
use std::io;

fn main() {
    let secret: u32 = rand::random_range(1..=100);
    let mut turn = 0;
    loop {
        turn += 1;
        if turn > 7 {
            println!("Out of guesses. The number was {secret}.");
            break;
        }
        println!("Guess {turn} of 7:");
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Type a number from 1 to 100. That turn is lost.");
                continue;
            }
        };
        if !(1..=100).contains(&guess) {
            println!("Type a number from 1 to 100. That turn is lost.");
            continue;
        }
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}