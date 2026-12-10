use std::sync::{Mutex, mpsc};
use std::thread;

fn main() {
    let readings = vec![12, 7, 30, 4, 18, 25, 9, 16];

    // Scoped threads may borrow `readings`: every thread is joined before scope returns.
    let maxima: Vec<i32> = thread::scope(|s| {
        let handles: Vec<_> = readings
            .chunks(3)
            .map(|chunk| s.spawn(move || *chunk.iter().max().unwrap()))
            .collect(); // start every thread before joining any of them
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("max per chunk: {maxima:?}");

    // The same job with a channel: workers send results, the receiver ends when all senders are gone.
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        for (i, chunk) in readings.chunks(3).enumerate() {
            let tx = tx.clone();
            s.spawn(move || tx.send((i, chunk.iter().sum::<i32>())).unwrap());
        }
    });
    drop(tx);
    let mut sums: Vec<(usize, i32)> = rx.iter().collect();
    sums.sort();
    println!("sum per chunk: {sums:?}");

    // And with a lock: fine for a small shared result, but every thread takes turns on it.
    let total = Mutex::new(0);
    thread::scope(|s| {
        for chunk in readings.chunks(3) {
            let total = &total;
            s.spawn(move || *total.lock().unwrap() += chunk.iter().sum::<i32>());
        }
    });
    println!("total: {}", total.into_inner().unwrap());
}