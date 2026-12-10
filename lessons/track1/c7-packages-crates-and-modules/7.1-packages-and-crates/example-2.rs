// In a real project, Stats and analyse live in src/lib.rs and main in src/main.rs.
struct Stats {
    words: usize,
    longest: String,
}

fn analyse(text: &str) -> Stats {
    let mut words = 0;
    let mut longest = "";
    for word in text.split_whitespace() {
        words += 1;
        if word.len() > longest.len() {
            longest = word;
        }
    }
    Stats { words, longest: longest.to_string() }
}

fn main() {
    // main only gathers input and prints; the logic lives in the "library" part above
    let text = "packages contain crates and crates contain modules";
    let stats = analyse(text);
    println!("{} words, longest: {}", stats.words, stats.longest);
}