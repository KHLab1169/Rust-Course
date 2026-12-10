fn longest(words: Vec<String>) -> String {
    let mut best = String::new();
    for word in words {
        if word.len() > best.len() {
            best.push_str(&word);
        }
    }
    best
}
