use std::collections::HashMap;

fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for w in words {
        let key = w.len().to_string();
        groups.entry(key).or_default().push(w.to_string());
    }
    groups.into_values().collect()
}

fn main() {
    println!("{:?}", group_anagrams(&["listen", "silent", "enlist", "rust", "trust"]));
}
