fn last_word(s: &str) -> &str {
    for (i, &byte) in s.as_bytes().iter().enumerate() {
        if byte == b' ' {
            return &s[i + 1..];
        }
    }
    s
}

fn main() {
    println!("{}", last_word("the quick brown fox"));
    println!("{}", last_word("rust"));
}
