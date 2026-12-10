use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    let mut guess = String::new();          // an empty, growable string
    io::stdin()
        .read_line(&mut guess)              // append what the user types
        .expect("Failed to read line");     // stop with a message if it fails

    println!("You guessed: {}", guess.trim());
}