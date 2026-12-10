use std::collections::HashSet;
use std::hash::{Hash, Hasher};

#[derive(Debug)]
struct Email(String);

impl PartialEq for Email {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)          // case-insensitive equality...
    }
}
impl Eq for Email {}

impl Hash for Email {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);                            // ...but case-sensitive hashing: a bug
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct FixedEmail(String);

impl FixedEmail {
    fn new(s: &str) -> Self {
        FixedEmail(s.to_ascii_lowercase())             // normalise once; derive the rest
    }
}

fn main() {
    let a = Email("Ada@Example.com".into());
    let b = Email("ada@example.com".into());
    println!("equal? {}", a == b);
    let mut set = HashSet::new();
    set.insert(a);
    println!("buggy set contains the equal value? {}", set.contains(&b));

    let mut fixed = HashSet::new();
    fixed.insert(FixedEmail::new("Ada@Example.com"));
    println!("fixed set contains it? {}", fixed.contains(&FixedEmail::new("ada@example.com")));
}