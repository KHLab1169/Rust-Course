use std::collections::HashMap;

pub fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in words {
        map.insert(w.to_string(), w.len());
    }
    map
}

pub fn shout_all(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for w in words {
        let mut s = String::new();
        s.push_str(&w.to_uppercase());
        s.push('!');
        out.push(s);
    }
    out
}