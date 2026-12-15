use std::thread;
use std::time::Duration;

fn squares(n: u64) -> Vec<u64> {
    let handles: Vec<thread::JoinHandle<u64>> = (1..=n)
        .map(|i| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis((n + 1 - i) * 10));
                i * i
            })
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

fn main() {
    println!("{:?}", squares(5));
}
