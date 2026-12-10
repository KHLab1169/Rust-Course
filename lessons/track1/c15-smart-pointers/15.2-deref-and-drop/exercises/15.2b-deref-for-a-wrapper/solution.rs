use std::ops::Deref;

struct Name(String);

impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let n = Name(String::from("kevon"));
    println!("{} has {} letters", shout(&n), n.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn derefs() {
        let n = Name("ab".into());
        assert_eq!(n.len(), 2);
        assert_eq!(shout(&n), "AB");
    }
}