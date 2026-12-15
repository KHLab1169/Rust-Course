use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    fn next(&self) -> u64 {
        todo!()
    }
}

fn generate(threads: usize, per: usize) -> Vec<u64> {
    todo!()
}

fn main() {
    let ids = generate(8, 1000);
    let unique: HashSet<_> = ids.iter().collect();
    println!("{} ids, {} unique", ids.len(), unique.len());
}
