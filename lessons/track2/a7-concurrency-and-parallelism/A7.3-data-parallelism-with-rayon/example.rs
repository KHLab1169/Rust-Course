use rayon::prelude::*;
use std::time::Instant;

fn is_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn main() {
    let t = Instant::now();
    let seq = (1..2_000_000u64).filter(|&n| is_prime(n)).count();
    let t_seq = t.elapsed();
    let t = Instant::now();
    let par = (1..2_000_000u64).into_par_iter().filter(|&n| is_prime(n)).count();
    let t_par = t.elapsed();
    println!("{seq} primes sequential in {t_seq:?}, {par} parallel in {t_par:?}");
    println!("threads available: {}", rayon::current_num_threads());

    let mut v: Vec<u32> = (0..1_000_000).rev().collect();
    v.par_sort_unstable();
    println!("sorted: {}", v.windows(2).all(|w| w[0] <= w[1]));
}