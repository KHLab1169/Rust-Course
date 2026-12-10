use std::fmt::Display;

fn longest_with_note<'a, T>(x: &'a str, y: &'a str, note: T) -> &'a str
where
    T: Display,
{
    println!("note: {note}");
    if x.len() >= y.len() { x } else { y }
}

fn largest<'a, T>(items: &'a [T]) -> Option<&'a T>
where
    T: PartialOrd,
{
    let mut best: Option<&T> = None;
    for item in items {
        match best {
            Some(b) if b >= item => {}                    // keep the one we have
            _ => best = Some(item),
        }
    }
    best
}

struct Labelled<'a, T> {
    label: &'a str,
    value: T,
}

impl<'a, T: Display + PartialOrd> Labelled<'a, T> {
    fn show(&self) -> String {
        format!("{}: {}", self.label, self.value)
    }
    fn larger<'b>(&'b self, other: &'b Labelled<'a, T>) -> &'b Labelled<'a, T> {
        if self.value >= other.value { self } else { other }
    }
}

fn main() {
    println!("{}", longest_with_note("apples", "kiwis", 42));
    let words = ["tea", "rooibos", "matcha", "chai"];
    println!("{:?}", largest(&words));
    println!("{:?}", largest(&[3, -9, 7, 1]));
    let names = String::from("speed");
    let a = Labelled { label: &names, value: 88.5 };
    let b = Labelled { label: "limit", value: 100.0 };
    println!("{} / {} -> larger: {}", a.show(), b.show(), a.larger(&b).show());
}