/// Question: return the first character that appears only once, or None.
/// Test cases stated first: "" -> None, "a" -> 'a', "aabbc" -> 'c', "abab" -> None, "éaé" -> 'a'.
use std::collections::HashMap;

fn first_unique(s: &str) -> Option<char> {
    let mut counts = HashMap::new();
    for c in s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    s.chars().find(|c| counts[c] == 1)
}

fn main() {
    for (input, want) in [("", None), ("a", Some('a')), ("aabbc", Some('c')), ("abab", None), ("éaé", Some('a'))] {
        let got = first_unique(input);
        println!("{input:?} -> {got:?} {}", if got == want { "ok" } else { "WRONG" });
    }
}