use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn tracked() {
    todo!()
}

fn calls() -> usize {
    todo!()
}
fn main() {
    for _ in 0..5 {
        tracked();
    }
    println!("tracked() was called {} times", calls());
    // static mut COUNT: usize would need `unsafe` on every read and
    // write, and two threads updating it at once is undefined
    // behaviour. Atomics make the same thing safe and thread-safe.
}
