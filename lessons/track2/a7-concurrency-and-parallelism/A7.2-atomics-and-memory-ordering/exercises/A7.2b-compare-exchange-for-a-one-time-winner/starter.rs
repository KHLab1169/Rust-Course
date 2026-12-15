use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

fn race(threads: u32) -> (u32, usize) {
    todo!()
}

fn main() {
    let (winner, wins) = race(16);
    println!("thread {winner} won ({wins} winner)");
}
