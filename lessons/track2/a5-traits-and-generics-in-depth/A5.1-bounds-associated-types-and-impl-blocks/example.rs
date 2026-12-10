use std::collections::{BTreeSet, HashMap};
use std::hash::Hash;

/// Counts occurrences of each item from any iterable source.
fn frequencies<I>(items: I) -> HashMap<I::Item, usize>
where
    I: IntoIterator,
    I::Item: Hash + Eq,
{
    let mut m = HashMap::new();
    for it in items {
        *m.entry(it).or_insert(0) += 1;
    }
    m
}

fn total<I>(items: I) -> f64
where
    I: IntoIterator,
    I::Item: Into<f64>,
{
    items.into_iter().map(Into::into).sum()
}

fn main() {
    let words = frequencies("a b a c b a".split(' '));
    let chars = frequencies("hello".chars());
    let set: BTreeSet<u8> = [3, 1, 2].into();
    println!("{} {} {}", words["a"], chars[&'l'], frequencies(&set).len());
    println!("{} {}", total(vec![1u8, 2, 3]), total([0.5f32, 0.25]));
}