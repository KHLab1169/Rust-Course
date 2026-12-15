use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    fn next(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed) + 1
    }
}

fn generate(threads: usize, per: usize) -> Vec<u64> {
    let g = IdGen { next: AtomicU64::new(1) };
    thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(|| (0..per).map(|_| g.next()).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

fn main() {
    let ids = generate(8, 1000);
    let unique: HashSet<_> = ids.iter().collect();
    println!("{} ids, {} unique", ids.len(), unique.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_unique() {
        let ids = generate(8, 1000);
        let set: HashSet<_> = ids.iter().collect();
        assert_eq!(set.len(), 8000);
    }
}
