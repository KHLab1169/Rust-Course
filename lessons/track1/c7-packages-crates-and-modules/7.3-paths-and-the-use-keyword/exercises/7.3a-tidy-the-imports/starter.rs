use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::BTreeMap;
use std::io;

fn main() {
    let mut h: HashMap<&str, i32> = HashMap::new();
    h.insert("a", 1);
    let mut s: HashSet<i32> = HashSet::new();
    s.insert(1);
    s.insert(2);
    s.insert(2); // already there: a set keeps one of each
    let mut b: BTreeMap<i32, &str> = BTreeMap::new();
    b.insert(2, "two");
    b.insert(1, "one"); // a BTreeMap keeps its keys sorted
    let _stdin = io::stdin();
    println!("{h:?} {} {b:?}", s.len());
}
