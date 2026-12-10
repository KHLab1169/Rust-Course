fn word_count(text: String) -> usize {
    text.split_whitespace().count()
}

fn main() {
    let essay = String::from("Rust moves values into functions");
    let words = word_count(essay);
    println!("{words} words in: {essay}");
}