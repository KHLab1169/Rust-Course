use std::thread;

fn parallel_sum(data: &[u64], parts: usize) -> u64 {
    let size = (data.len() / parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(size)
            .take(parts)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn main() {
    let data: Vec<u64> = (1..=1_000_000).collect();
    let n = data.len() as u64;
    println!("{} (expected {})", parallel_sum(&data, 4), n * (n + 1) / 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_formula() {
        let d: Vec<u64> = (1..=1000).collect();
        assert_eq!(parallel_sum(&d, 4), 500500);
        assert_eq!(parallel_sum(&d, 3), 500500);
    }
}
