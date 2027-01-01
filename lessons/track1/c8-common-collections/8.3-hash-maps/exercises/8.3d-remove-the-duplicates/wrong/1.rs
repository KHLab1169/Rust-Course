use std::collections::HashSet;

fn dedup_keep_order(v: &[i32]) -> Vec<i32> {
    let _unused: HashSet<i32> = HashSet::new();
    let mut out = v.to_vec();
    out.sort();
    out.dedup();
    out
}

fn main() {
    println!("{:?}", dedup_keep_order(&[3, 1, 3, 2, 1]));
}
