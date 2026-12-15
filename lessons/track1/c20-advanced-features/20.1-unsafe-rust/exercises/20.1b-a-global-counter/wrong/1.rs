use std::cell::Cell;

thread_local! {
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn tracked() {
    CALLS.with(|c| c.set(c.get() + 1));
}

fn calls() -> usize {
    CALLS.with(|c| c.get())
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
