use std::collections::VecDeque;
use std::time::Instant;

fn main() {
    let n = 60_000;
    let mut v: Vec<u32> = (0..n).collect();
    let start = Instant::now();
    while !v.is_empty() {
        v.remove(0);                                // shifts every remaining element
    }
    let t_vec = start.elapsed();

    let mut d: VecDeque<u32> = (0..n).collect();
    let start = Instant::now();
    while d.pop_front().is_some() {}
    let t_deque = start.elapsed();
    println!("VecDeque at least 20x faster at draining from the front: {}", t_vec > t_deque * 20);
}