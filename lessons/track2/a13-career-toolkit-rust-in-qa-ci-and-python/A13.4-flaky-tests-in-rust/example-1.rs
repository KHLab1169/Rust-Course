use std::collections::{BTreeMap, HashMap};

fn tags(text: &str) -> HashMap<&str, usize> {
    let mut m = HashMap::new();
    for w in text.split_whitespace().filter(|w| w.starts_with('#')) {
        *m.entry(w).or_insert(0) += 1;
    }
    m
}

fn main() {
    let t = tags("#rust is #fast and #rust is #safe");
    // Flaky: `t.keys().collect::<Vec<_>>() == vec!["#rust", "#fast", "#safe"]` depends on hash order.
    let mut keys: Vec<_> = t.keys().copied().collect();
    keys.sort();
    println!("sorted keys: {keys:?}");
    let ordered: BTreeMap<_, _> = t.into_iter().collect();
    println!("as BTreeMap: {ordered:?}");
}