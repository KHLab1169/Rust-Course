use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];
    for id in 0..10 {
        let counter = Arc::clone(&counter);
        let log = Arc::clone(&log);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;                 // lock, add, unlock at the semicolon
            }
            log.lock().unwrap().push(id);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let mut ids = log.lock().unwrap().clone();
    ids.sort();
    println!("counter = {} (expected 10000)", *counter.lock().unwrap());
    println!("threads that finished: {ids:?}");
    println!("Arc owners left: {}", Arc::strong_count(&counter));
}