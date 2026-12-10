use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn new_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)                // unique ids, no lock
}

fn main() {
    let hits = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..8).map(|_| {
        let hits = Arc::clone(&hits);
        thread::spawn(move || {
            for _ in 0..10_000 {
                hits.fetch_add(1, Ordering::Relaxed);
            }
        })
    }).collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("hits: {} (expected 80000)", hits.load(Ordering::Relaxed));

    let stop = Arc::new(AtomicBool::new(false));
    let worked = Arc::new(AtomicUsize::new(0));
    let worker = {
        let (stop, worked) = (Arc::clone(&stop), Arc::clone(&worked));
        thread::spawn(move || {
            while !stop.load(Ordering::Acquire) {
                worked.fetch_add(1, Ordering::Relaxed);
                thread::yield_now();
            }
        })
    };
    thread::sleep(std::time::Duration::from_millis(20));
    stop.store(true, Ordering::Release);
    worker.join().unwrap();
    println!("worker stopped cleanly after doing some work: {}", worked.load(Ordering::Relaxed) > 0);

    let max_seen = AtomicU64::new(0);
    for reading in [17, 42, 8, 99, 63] {
        let mut current = max_seen.load(Ordering::Relaxed);
        while reading > current {
            match max_seen.compare_exchange(current, reading, Ordering::AcqRel, Ordering::Relaxed) {
                Ok(_) => break,
                Err(actual) => current = actual,          // someone else changed it: retry
            }
        }
    }
    println!("max reading: {}", max_seen.load(Ordering::Relaxed));
    let ids: Vec<u64> = (0..3).map(|_| new_id()).collect();
    println!("ids: {ids:?}");
}