use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn top_k(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut heap: BinaryHeap<(usize, Reverse<&str>)> = counts.into_iter().map(|(w, c)| (c, Reverse(w))).collect();
    let mut out = Vec::new();
    while out.len() + 1 < k {
        match heap.pop() {
            Some((c, Reverse(w))) => out.push((w.to_string(), c)),
            None => break,
        }
    }
    out
}

fn main() {
    println!("{:?}", top_k("b a c a b a d", 2));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ties_alphabetical() {
        assert_eq!(top_k("x y z y x", 2), vec![("x".to_string(), 2), ("y".to_string(), 2)]);
    }
}
