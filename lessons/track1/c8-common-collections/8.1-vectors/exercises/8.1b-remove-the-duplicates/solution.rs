use std::collections::HashSet;

fn dedup_keep_order(v: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &x in v {
        if seen.insert(x) {
            out.push(x);
        }
    }
    out
}

fn main() {
    println!("{:?}", dedup_keep_order(&[3, 1, 3, 2, 1]));
}