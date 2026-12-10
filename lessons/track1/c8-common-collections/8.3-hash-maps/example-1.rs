use std::collections::HashMap;

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("\"the\" appears {} times", counts["the"]);
    let mut by_word: Vec<(&str, u32)> = counts.into_iter().collect();
    by_word.sort();
    println!("first three words: {:?}", &by_word[..3]);

    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert(String::from("tea"), 10);
    let old = stock.insert(String::from("tea"), 12);
    println!("overwrote tea: old value {old:?}");
    if let Some(n) = stock.get_mut("tea") {
        *n -= 2;                                     // change a value that is already there
    }
    stock.entry(String::from("cake")).or_insert(5); // add one that is missing
    let mut items: Vec<_> = stock.iter().collect();
    items.sort();
    println!("stock: {items:?}");
    println!("scones: {:?}, tea: {:?}", stock.get("scones"), stock.get("tea"));

    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for name in ["ada", "ben", "alan", "bea", "cy"] {
        groups.entry(name.chars().next().unwrap()).or_default().push(name);
    }
    let mut keys: Vec<_> = groups.keys().copied().collect();
    keys.sort();
    for k in keys {
        println!("{k}: {:?}", groups[&k]);
    }
}