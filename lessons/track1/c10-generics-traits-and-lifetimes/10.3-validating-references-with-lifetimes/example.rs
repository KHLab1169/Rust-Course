fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

struct Excerpt<'a> {
    part: &'a str,          // the struct cannot outlive the text it points into
}

impl<'a> Excerpt<'a> {
    fn announce(&self, msg: &str) -> &str {   // elision: the result borrows from self
        println!("Attention: {msg}");
        self.part
    }
}

fn main() {
    let s1 = String::from("long string is long");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(s1.as_str(), s2.as_str());
        println!("longest: {result}");      // fine: both still alive here
    }
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();
    let e = Excerpt { part: first };
    println!("{}", e.announce("excerpt"));
    let s: &'static str = "lives for the whole program";
    println!("{s}");
}