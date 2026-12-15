use std::thread;

fn parallel_sum(data: &[u64], parts: usize) -> u64 {
    todo!()
}

fn main() {
    let data: Vec<u64> = (1..=1_000_000).collect();
    let n = data.len() as u64;
    println!("{} (expected {})", parallel_sum(&data, 4), n * (n + 1) / 2);
}
