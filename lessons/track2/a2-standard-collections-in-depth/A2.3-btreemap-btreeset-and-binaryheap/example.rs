use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

fn main() {
    let mut events: BTreeMap<u32, &str> = BTreeMap::new();
    events.insert(930, "standup");
    events.insert(1400, "review");
    events.insert(1100, "deploy");
    for (time, name) in events.range(1000..1500) {
        println!("{time:04}: {name}");
    }

    let mut heap = BinaryHeap::new();
    for (prio, job) in [(2, "email"), (9, "outage"), (5, "report")] {
        heap.push((prio, job));
    }
    while let Some((p, job)) = heap.pop() {
        print!("{job}({p}) ");
    }
    println!();

    let mut min_heap = BinaryHeap::new();
    for d in [7, 3, 9] { min_heap.push(Reverse(d)); }
    println!("smallest: {:?}", min_heap.peek().map(|r| r.0));
}