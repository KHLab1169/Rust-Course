use std::sync::mpsc;
use std::thread;

fn run_workers(workers: u32) -> Vec<(u32, u32)> {
    todo!()
}

fn main() {
    for (id, r) in run_workers(3) {
        println!("worker {id}: {r}");
    }
}
