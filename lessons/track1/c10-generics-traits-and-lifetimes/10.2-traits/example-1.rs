use std::fmt::{self, Display};

trait Summary {
    fn author(&self) -> String;
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.author())   // default, built on the required method
    }
}

struct Article {
    headline: String,
    author: String,
}

struct Post {
    user: String,
    text: String,
}

impl Summary for Article {
    fn author(&self) -> String {
        self.author.clone()
    }
    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.author)   // override
    }
}

impl Summary for Post {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

impl Display for Post {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.author(), self.text)
    }
}

fn notify(item: &impl Summary) -> String {
    format!("Breaking! {}", item.summarize())
}

fn headline_and_full<T>(item: &T) -> String
where
    T: Summary + Display,
{
    format!("{} || {}", item.summarize(), item)
}

fn main() {
    let a = Article { headline: String::from("Rust 2026 edition announced"), author: String::from("Ada") };
    let p = Post { user: String::from("ferris"), text: String::from("traits are great") };
    println!("{}", notify(&a));
    println!("{}", notify(&p));
    println!("{}", headline_and_full(&p));
}