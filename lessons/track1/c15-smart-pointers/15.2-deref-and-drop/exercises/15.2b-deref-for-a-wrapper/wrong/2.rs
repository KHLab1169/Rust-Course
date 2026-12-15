use std::ops::Deref;

struct Name(String);

impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        self.0.split(' ').next().unwrap()
    }
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let n = Name(String::from("noor"));
    println!("{} has {} letters", shout(&n), n.len());
}
