use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(Mutex::new(0));
    let b = Arc::new(Mutex::new(0));

    // Fixed version: both threads lock a, then b.
    // (Locking b then a in the second thread can deadlock.)
    let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
    let t1 = thread::spawn(move || {
        let mut x = a1.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let mut y = b1.lock().unwrap();
        *x += 1;
        *y += 1;
    });
    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let t2 = thread::spawn(move || {
        let mut x = a2.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let mut y = b2.lock().unwrap();
        *x += 10;
        *y += 10;
    });
    t1.join().unwrap();
    t2.join().unwrap();
    println!("a = {}, b = {}", a.lock().unwrap(), b.lock().unwrap());
}