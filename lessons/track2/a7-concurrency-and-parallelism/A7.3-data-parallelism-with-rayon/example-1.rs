use rayon::prelude::*;
use std::time::Instant;

fn collatz_len(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn main() {
    let limit = 300_000u64;

    let start = Instant::now();
    let serial = (1..limit).map(|n| (collatz_len(n), n)).max().unwrap();
    let t_serial = start.elapsed();

    let start = Instant::now();
    let parallel = (1..limit).into_par_iter().map(|n| (collatz_len(n), n)).max().unwrap();
    let t_parallel = start.elapsed();

    println!("longest chain below {limit}: {} steps, starting at {}", serial.0, serial.1);
    println!("same answer in parallel: {}", serial == parallel);
    let cores = rayon::current_num_threads();
    println!("worker threads: {}; parallel faster: {}", if cores > 1 { "several" } else { "one" }, cores == 1 || t_parallel < t_serial);

    let mut words: Vec<String> = (0..50_000).map(|i| format!("w{}", (i * 7919) % 50_000)).collect();
    words.par_sort_unstable();
    let total_len: usize = words.par_iter().map(|w| w.len()).sum();
    println!("sorted {} words, first {:?}, total length {}", words.len(), &words[..3], total_len);
}