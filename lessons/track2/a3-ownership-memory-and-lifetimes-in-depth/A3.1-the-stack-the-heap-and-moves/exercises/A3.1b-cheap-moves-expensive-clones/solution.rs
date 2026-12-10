use std::hint::black_box;
use std::time::Instant;

fn consume(v: Vec<u64>) -> usize {
    black_box(v.len())
}

fn main() {
    let v: Vec<u64> = (0..10_000_000).collect();
    let t = Instant::now();
    let c = v.clone();
    println!("clone: {:?}", t.elapsed());
    let t = Instant::now();
    let n = consume(v);
    println!("move:  {:?} ({n} items)", t.elapsed());
    black_box(c);
}