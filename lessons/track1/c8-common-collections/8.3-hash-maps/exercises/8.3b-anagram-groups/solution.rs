use std::collections::HashMap;

fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for w in words {
        let mut letters: Vec<char> = w.to_lowercase().chars().collect();
        letters.sort_unstable();
        let key: String = letters.into_iter().collect();
        groups.entry(key).or_default().push(w.to_string());
    }
    groups.into_values().collect()
}

fn main() {
    println!("{:?}", group_anagrams(&["listen", "silent", "enlist", "rust", "trust"]));
}