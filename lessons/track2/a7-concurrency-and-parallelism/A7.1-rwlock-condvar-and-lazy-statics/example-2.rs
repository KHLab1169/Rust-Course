use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Bounded<T> {
    items: Mutex<VecDeque<T>>,
    not_empty: Condvar,
    not_full: Condvar,
    cap: usize,
}

impl<T> Bounded<T> {
    fn push(&self, item: T) {
        let mut q = self.not_full.wait_while(self.items.lock().unwrap(), |q| q.len() >= self.cap).unwrap();
        q.push_back(item);
        self.not_empty.notify_one();
    }
    fn pop(&self) -> T {
        let mut q = self.not_empty.wait_while(self.items.lock().unwrap(), |q| q.is_empty()).unwrap();
        let item = q.pop_front().unwrap();
        self.not_full.notify_one();
        item
    }
}

fn main() {
    let q = Arc::new(Bounded { items: Mutex::new(VecDeque::new()), not_empty: Condvar::new(), not_full: Condvar::new(), cap: 2 });
    let producer = {
        let q = Arc::clone(&q);
        thread::spawn(move || {
            for i in 1..=6 {
                q.push(i);                       // blocks whenever 2 items are waiting
            }
        })
    };
    let received: Vec<i32> = (0..6).map(|_| q.pop()).collect();
    producer.join().unwrap();
    println!("received in order: {received:?} with at most 2 queued at a time");
}