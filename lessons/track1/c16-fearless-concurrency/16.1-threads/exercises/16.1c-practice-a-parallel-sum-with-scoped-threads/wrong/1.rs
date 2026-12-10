use std::thread;

pub fn parallel_sum(values: &[i64], parts: usize) -> i64 {
    if values.is_empty() {
        return 0;
    }
    let size = values.len().div_ceil(parts.max(1));
    thread::scope(|s| {
        let handles: Vec<_> = values[1..].chunks(size).map(|chunk| s.spawn(move || chunk.iter().sum::<i64>())).collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}
