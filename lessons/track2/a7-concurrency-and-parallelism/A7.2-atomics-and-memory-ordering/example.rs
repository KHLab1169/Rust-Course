use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() {
    let requests = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));

    let workers: Vec<_> = (0..4).map(|_| {
        let (requests, stop) = (Arc::clone(&requests), Arc::clone(&stop));
        thread::spawn(move || {
            while !stop.load(Ordering::Acquire) {
                requests.fetch_add(1, Ordering::Relaxed);   // just a count: Relaxed is enough
                thread::sleep(Duration::from_millis(1));
            }
        })
    }).collect();

    thread::sleep(Duration::from_millis(50));
    stop.store(true, Ordering::Release);                    // publish the stop request
    for w in workers { w.join().unwrap(); }
    println!("handled some requests: {}", requests.load(Ordering::Relaxed) > 0);

    let max = AtomicU64::new(10);
    let _ = max.fetch_max(42, Ordering::Relaxed);
    let swapped = max.compare_exchange(42, 7, Ordering::AcqRel, Ordering::Acquire);
    println!("{swapped:?} now {}", max.load(Ordering::Relaxed));
}