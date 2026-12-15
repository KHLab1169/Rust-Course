use std::sync::mpsc;
use std::thread;

fn run_workers(workers: u32) -> Vec<(u32, u32)> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=workers {
        let tx = tx.clone();
        thread::spawn(move || {
            let result: u32 = (1..=id * 100).sum();
            tx.send((id, result)).unwrap();
        });
    }
    drop(tx); // otherwise rx waits forever for this sender
    let mut results: Vec<(u32, u32)> = rx.iter().collect();
    results.sort();
    results
}

fn main() {
    for (id, r) in run_workers(3) {
        println!("worker {id}: {r}");
    }
}
