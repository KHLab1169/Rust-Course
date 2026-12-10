use std::collections::{BTreeSet, HashMap};
use std::fmt::Display;

fn total<I: IntoIterator<Item = u32>>(items: I) -> u32 {
    items.into_iter().sum()
}

fn join_all<I>(items: I, sep: &str) -> String
where
    I: IntoIterator,
    I::Item: Display,
{
    items.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(sep)
}

fn long_words<'a>(text: &'a str, min: usize) -> impl Iterator<Item = &'a str> + 'a {
    text.split_whitespace().filter(move |w| w.len() >= min)
}

struct Pair<T> {
    a: T,
    b: T,
}

impl<T: PartialOrd + Display> Pair<T> {
    fn largest(&self) -> String {
        format!("largest is {}", if self.a >= self.b { &self.a } else { &self.b })
    }
}

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        self.to_string().to_uppercase() + "!"
    }
}

fn main() {
    println!("{} {} {} {}", total(vec![1, 2, 3]), total([10, 20]), total(1..=100), total(BTreeSet::from([5, 5, 6])));
    let ages = HashMap::from([("ada", 36)]);
    println!("{} | {} | {}", join_all([1.5, 2.25], ", "), join_all(vec!["tea", "cake"], " + "), join_all(ages.values(), ""));
    println!("{:?}", long_words("generic code serves many types precisely", 6).collect::<Vec<_>>());
    println!("{} / {}", Pair { a: 3, b: 9 }.largest(), Pair { a: "pear", b: "apple" }.largest());
    println!("{} {}", "hello".shout(), 42.shout());
}