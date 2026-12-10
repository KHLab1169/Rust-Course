use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

struct Shared {
    ready: AtomicBool,
    data: std::sync::Mutex<Vec<u32>>,
}

fn main() {
    let shared = Arc::new(Shared { ready: AtomicBool::new(false), data: std::sync::Mutex::new(vec![]) });
    let producer = {
        let s = Arc::clone(&shared);
        thread::spawn(move || {
            s.data.lock().unwrap().extend([3, 1, 4, 1, 5]);
            s.ready.store(true, Ordering::Release);        // everything above is published
        })
    };
    while !shared.ready.load(Ordering::Acquire) {          // sees everything before the Release
        std::hint::spin_loop();
    }
    println!("consumer sees {:?}", shared.data.lock().unwrap());
    producer.join().unwrap();
}