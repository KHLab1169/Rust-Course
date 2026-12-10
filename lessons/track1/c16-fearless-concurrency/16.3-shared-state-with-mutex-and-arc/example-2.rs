use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let balance = Arc::new(Mutex::new(100));
    let b = Arc::clone(&balance);
    let result = thread::spawn(move || {
        let mut guard = b.lock().unwrap();
        *guard -= 30;
        panic!("crashed halfway through a transfer");
    })
    .join();
    println!("worker thread failed: {}", result.is_err());
    match balance.lock() {
        Ok(v) => println!("balance {}", *v),
        Err(poisoned) => println!("lock is poisoned; the data may be inconsistent: {}", *poisoned.into_inner()),
    }
}