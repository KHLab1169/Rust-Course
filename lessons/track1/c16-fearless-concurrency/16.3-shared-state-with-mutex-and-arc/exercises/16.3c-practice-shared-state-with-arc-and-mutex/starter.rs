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
        todo!()
    }

    pub fn count(&self, item: &str) -> i64 {
        todo!()
    }
}

pub fn stress(threads: usize, adds_per_thread: usize) -> i64 {
    todo!()
}
