use std::collections::HashMap;

type Counts = HashMap<String, usize>;

fn add_doc(mut counts: Counts, doc: &str) -> Counts {
    for word in doc.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

fn merge(mut a: Counts, b: Counts) -> Counts {
    for (word, n) in b {
        if let Some(total) = a.get_mut(&word) {
            *total += n;
        }
    }
    a
}

// In your project, with rayon (cargo add rayon) and use rayon::prelude::*; at the top:
//
// fn word_freq(docs: &[String]) -> Counts {
//     docs.par_iter().fold(Counts::new, |counts, doc| add_doc(counts, doc)).reduce(Counts::new, merge)
// }
//
// #[test]
// fn matches_sequential() {
//     let docs: Vec<String> = (0..1000).map(|i| format!("Rust is fast and rust is safe {}", i % 7)).collect();
//     let sequential = docs.iter().fold(Counts::new(), |counts, doc| add_doc(counts, doc));
//     assert_eq!(word_freq(&docs), sequential);
// }

fn main() {
    // One thread's work at a time. In your project, rayon's fold and reduce call the same two functions.
    let first = ["Rust is fast", "and fun"].into_iter().fold(Counts::new(), add_doc);
    let second = ["rust is safe"].into_iter().fold(Counts::new(), add_doc);
    let total = merge(first, second);
    println!("rust: {}, fast: {}", total["rust"], total["fast"]);
}
