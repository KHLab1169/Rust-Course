use std::time::Instant;

struct Timer {
    label: &'static str,
    start: Instant,
}

impl Timer {
    fn new(label: &'static str) -> Timer {
        Timer { label, start: Instant::now() }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{} took {:?}", self.label, self.start.elapsed());
    }
}

fn main() {
    {
        let _t = Timer::new("summing");
        let s: u64 = (1..=5_000_000u64).sum();
        println!("sum = {s}");
    }
    println!("done");
}