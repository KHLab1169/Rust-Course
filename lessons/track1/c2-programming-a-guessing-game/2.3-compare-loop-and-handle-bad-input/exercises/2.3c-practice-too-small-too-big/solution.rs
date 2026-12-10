use std::cmp::Ordering;

fn feedback(secret: u32, guess: u32) -> String {
    match guess.cmp(&secret) {
        Ordering::Less => String::from("Too small!"),
        Ordering::Greater => String::from("Too big!"),
        Ordering::Equal => String::from("You win!"),
    }
}