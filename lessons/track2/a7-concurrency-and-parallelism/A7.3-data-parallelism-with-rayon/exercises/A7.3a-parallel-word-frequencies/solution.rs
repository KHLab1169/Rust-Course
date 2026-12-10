use rayon::prelude::*;
use std::collections::HashMap;

fn word_freq(docs: &[String]) -> HashMap<String, usize> {
    docs.par_iter()
        .fold(HashMap::new, |mut m: HashMap<String, usize>, doc| {
            for w in doc.split_whitespace() {
                *m.entry(w.to_lowercase()).or_insert(0) += 1;
            }
            m
        })
        .reduce(HashMap::new, |mut a, b| {
            for (k, v) in b {
                *a.entry(k).or_insert(0) += v;
            }
            a
        })
}

fn main() {
    let docs: Vec<String> = (0..10_000).map(|i| format!("Rust is fast and rust is safe {}", i % 7)).collect();
    let f = word_freq(&docs);
    println!("rust: {}, safe: {}", f["rust"], f["safe"]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_sequential() {
        let docs = vec!["a b a".to_string(), "b c".to_string()];
        let f = word_freq(&docs);
        assert_eq!((f["a"], f["b"], f["c"]), (2, 2, 1));
    }
}