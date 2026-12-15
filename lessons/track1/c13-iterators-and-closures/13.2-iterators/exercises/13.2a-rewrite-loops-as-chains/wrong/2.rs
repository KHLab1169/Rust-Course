fn sum_odd_squares() -> u32 {
    (1..100).filter(|n| n % 2 == 1).map(|n| n * n).sum()
}

fn longest_word(s: &str) -> Option<&str> {
    s.split_whitespace().max_by_key(|w| w.len())
}

fn word_lengths(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for w in s.split_whitespace() {
        out.push(w.len());
    }
    out
}

fn main() {
    let s = "iterators make loops declarative";
    println!("{} {:?} {:?}", sum_odd_squares(), longest_word(s), word_lengths(s));
}
