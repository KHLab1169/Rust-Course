use std::fmt::Display;

pub trait Summary {
    fn author(&self) -> String;
    fn summarize(&self) -> String {           // default method
        format!("(Read more from {}...)", self.author())
    }
}

pub struct Tweet { pub username: String, pub content: String }
pub struct Article { pub title: String, pub by: String }

impl Summary for Tweet {
    fn author(&self) -> String { format!("@{}", self.username) }
    fn summarize(&self) -> String { format!("{}: {}", self.author(), self.content) }
}
impl Summary for Article {
    fn author(&self) -> String { self.by.clone() }   // uses the default summarize
}

fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn print_both<T, U>(a: &T, b: &U)
where
    T: Summary + Display,
    U: Summary,
{
    println!("{a} / {}", b.summarize());
}

impl std::fmt::Display for Tweet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "tweet by {}", self.username)
    }
}

fn main() {
    let t = Tweet { username: "rustlang".into(), content: "1.97 is out".into() };
    let a = Article { title: "Ownership".into(), by: "Noor".into() };
    notify(&t);
    notify(&a);
    print_both(&t, &a);
    println!("{}", a.title);
}