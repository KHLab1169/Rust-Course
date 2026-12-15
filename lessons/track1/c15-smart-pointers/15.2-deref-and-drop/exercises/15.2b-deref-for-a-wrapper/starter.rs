use std::ops::Deref;

struct Name(String);

impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        todo!()
    }
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let n = Name(String::from("noor"));
    println!("{} has {} letters", shout(&n), n.len());
}
