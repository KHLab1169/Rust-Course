use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3u32 {
        let tx = tx.clone();
        thread::spawn(move || {
            let result: u32 = (1..=id * 100).sum();
            tx.send((id, result)).unwrap();
        });
    }
    drop(tx); // otherwise rx waits forever for this sender
    let mut results: Vec<(u32, u32)> = rx.iter().collect();
    results.sort();
    for (id, r) in results {
        println!("worker {id}: {r}");
    }
}