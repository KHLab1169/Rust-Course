fn pig_latin(word: &str) -> String {
    let Some(c) = word.chars().next() else {
        return String::new();
    };
    if matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u') {
        format!("{word}-hay")
    } else {
        let rest = &word[1..];
        format!("{rest}-{c}ay")
    }
}

fn main() {
    for w in ["first", "apple", "élan"] {
        println!("{w} -> {}", pig_latin(w));
    }
}
