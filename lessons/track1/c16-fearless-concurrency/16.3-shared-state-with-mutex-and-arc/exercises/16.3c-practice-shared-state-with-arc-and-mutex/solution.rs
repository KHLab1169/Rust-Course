use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct Inventory {
    items: Arc<Mutex<HashMap<String, i64>>>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&self, item: &str, qty: i64) {
        let mut items = self.items.lock().unwrap();
        *items.entry(item.to_string()).or_insert(0) += qty;
    }

    pub fn count(&self, item: &str) -> i64 {
        self.items.lock().unwrap().get(item).copied().unwrap_or(0)
    }
}

pub fn stress(threads: usize, adds_per_thread: usize) -> i64 {
    let inv = Inventory::new();
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let inv = inv.clone();
            thread::spawn(move || {
                for _ in 0..adds_per_thread {
                    inv.add("widget", 1);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    inv.count("widget")
}