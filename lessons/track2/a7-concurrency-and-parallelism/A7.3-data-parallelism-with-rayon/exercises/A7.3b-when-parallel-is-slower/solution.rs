use rayon::prelude::*;
use std::hint::black_box;
use std::time::Instant;

fn time(label: &str, n: u64) {
    let v: Vec<u64> = (0..n).collect();
    let t = Instant::now();
    let a: u64 = black_box(&v).iter().sum();
    let seq = t.elapsed();
    let t = Instant::now();
    let b: u64 = black_box(&v).par_iter().sum();
    let par = t.elapsed();
    assert_eq!(a, b);
    println!("{label}: sequential {seq:?}, parallel {par:?}");
}

fn main() {
    rayon::current_num_threads(); // start the pool before timing
    time("1 thousand", 1_000);
    time("100 million", 100_000_000);
}