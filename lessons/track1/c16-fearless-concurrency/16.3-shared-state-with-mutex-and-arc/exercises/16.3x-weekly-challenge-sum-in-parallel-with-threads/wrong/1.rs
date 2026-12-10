use std::thread;

pub fn parallel_sum(data: Vec<u64>, parts: usize) -> u64 {
    if data.is_empty() {
        return 0;
    }
    let size = data.len().div_ceil(parts);
    let mut handles = Vec::new();
    for chunk in data.chunks(size) {
        let chunk = chunk.to_vec();
        handles.push(thread::spawn(move || chunk.iter().sum::<u64>()));
    }
    handles.into_iter().map(|h| h.join().unwrap()).max().unwrap_or(0)
}
