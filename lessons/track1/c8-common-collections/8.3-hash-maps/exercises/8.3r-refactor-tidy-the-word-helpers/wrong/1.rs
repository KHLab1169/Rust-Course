use std::collections::HashMap;

pub fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in words.iter() {
        let mut key = String::from("");
        key.push_str(w);
        map.insert(key, w.len());
    }
    map
}

pub fn shout_all(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for w in words.iter() {
        let mut s = String::from("");
        s.push_str(&w.to_uppercase());
        s.push('!');
        out.push(s);
    }
    out
}
