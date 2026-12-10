use std::thread;
use std::time::Duration;

fn main() {
    let handles: Vec<thread::JoinHandle<u64>> = (0..5u64)
        .map(|i| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(50 - i * 10));
                i * i
            })
        })
        .collect();
    let results: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{results:?}");
}