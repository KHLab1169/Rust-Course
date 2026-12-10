fn last_word(s: &str) -> &str {
    let mut start = 0;
    for (i, &byte) in s.as_bytes().iter().enumerate() {
        if byte == b' ' {
            start = i + 1; // the word after this space starts here
        }
    }
    &s[start..]
}

fn main() {
    println!("{}", last_word("the quick brown fox"));
    println!("{}", last_word("rust"));
}