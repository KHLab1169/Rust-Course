fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> usize {                           // elided: no annotation needed
        self.part.split_whitespace().count()
    }
    fn announce(&self, note: &str) -> &str {             // elision: result tied to &self
        println!("note: {note}");
        self.part
    }
}

fn first_sentence(text: &str) -> Excerpt<'_> {
    Excerpt { part: text.split('.').next().unwrap_or(text) }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago, never mind how long precisely.");
    let excerpt = first_sentence(&novel);
    println!("{excerpt:?}, {} words", excerpt.level());
    println!("{}", excerpt.announce("checking"));

    let a = String::from("long string is long");
    let result;
    {
        let b = String::from("xyz");
        result = longest(a.as_str(), b.as_str()).to_string();   // copy out before b dies
    }
    println!("longest: {result}");
    let static_text: &'static str = "lives for the whole program";
    println!("{}", longest(static_text, &a));
}