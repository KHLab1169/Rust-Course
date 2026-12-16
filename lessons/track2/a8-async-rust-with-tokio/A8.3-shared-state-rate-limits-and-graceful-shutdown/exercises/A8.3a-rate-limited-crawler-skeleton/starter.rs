use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts the fetches running now, and remembers the most there have been at once.
#[derive(Default)]
pub struct Gauge {
    current: AtomicUsize,
    max: AtomicUsize,
}

impl Gauge {
    pub fn start(&self) {
        todo!()
    }

    pub fn finish(&self) {
        todo!()
    }

    pub fn max(&self) -> usize {
        todo!()
    }
}

fn main() {
    let gauge = Gauge::default();
    gauge.start();
    gauge.start();
    gauge.finish();
    println!("peak concurrency {}", gauge.max());
}
