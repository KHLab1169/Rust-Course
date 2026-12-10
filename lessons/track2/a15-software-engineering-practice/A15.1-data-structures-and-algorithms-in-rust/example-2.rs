use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

fn main() {
    // Response times keyed by timestamp: BTreeMap keeps them in time order.
    let log = BTreeMap::from([(1000, 120), (1005, 940), (1010, 85), (1020, 1210), (1031, 230), (1040, 310)]);
    let window: Vec<_> = log.range(1005..1031).map(|(t, ms)| (*t, *ms)).collect();
    println!("between 1005 and 1030: {window:?}");

    // The 3 slowest requests without sorting everything: keep a min-heap of size 3.
    let mut heap = BinaryHeap::new();
    for &ms in log.values() {
        heap.push(Reverse(ms));
        if heap.len() > 3 {
            heap.pop(); // drops the smallest of the four
        }
    }
    let mut slowest: Vec<u32> = heap.into_iter().map(|Reverse(ms)| ms).collect();
    slowest.sort_unstable_by(|a, b| b.cmp(a));
    println!("three slowest: {slowest:?}");

    let sorted: Vec<u32> = log.values().copied().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    println!("first at least 300 ms is at index {}", sorted.partition_point(|&ms| ms < 300));
}