fn longest_word(text: &str) -> usize {
    let mut longest = 0;
    for word in text.split_whitespace() {
        if word.len() > longest {
            longest = word.len();
        }
    }
    longest
}

fn add_exclamation(text: &mut String) {
    text.push('!');
}

fn bump(counter: &mut u32) {
    *counter += 1;
}

fn main() {
    let mut message = String::from("borrowing is cheap");
    let r1 = &message;
    let r2 = &message;
    println!("{r1} / {r2} / longest word: {}", longest_word(&message));
    // r1 and r2 are not used after this line, so a mutable borrow is now allowed

    add_exclamation(&mut message);
    add_exclamation(&mut message);
    println!("{message}");

    let mut visits = 0;
    for _ in 0..3 {
        bump(&mut visits);
    }
    println!("visits: {visits}");
}