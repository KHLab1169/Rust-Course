fn sum_odd_squares() -> u32 {
    (1..100).filter(|n| n % 2 == 1).map(|n| n * n).sum()
}

fn longest_word(s: &str) -> Option<&str> {
    s.split_whitespace().max_by_key(|w| w.len())
}

fn word_lengths(s: &str) -> Vec<usize> {
    s.split_whitespace().map(|w| w.len()).collect()
}

fn main() {
    let s = "iterators make loops declarative";
    println!("{} {:?} {:?}", sum_odd_squares(), longest_word(s), word_lengths(s));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chains() {
        assert_eq!(sum_odd_squares(), 166650);
        assert_eq!(longest_word("a bbb cc"), Some("bbb"));
        assert_eq!(word_lengths("a bbb cc"), vec![1, 3, 2]);
    }
}