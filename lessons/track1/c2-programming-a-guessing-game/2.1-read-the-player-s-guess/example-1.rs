use std::io;

fn main() {
    println!("Guess the number! Please input your guess.");
    let mut guess = String::new();
    let bytes = io::stdin().read_line(&mut guess).expect("Failed to read line");
    println!("You guessed: {guess}");
    println!("read {bytes} bytes; debug form {guess:?}; trimmed {:?}", guess.trim());
}