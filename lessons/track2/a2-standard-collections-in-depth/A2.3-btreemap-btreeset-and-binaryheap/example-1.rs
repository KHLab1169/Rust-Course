use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

fn main() {
    let mut temps: BTreeMap<&str, i32> = BTreeMap::new();
    for (day, t) in [("2026-11-05", 4), ("2026-11-01", 9), ("2026-11-03", -2), ("2026-11-02", 7), ("2026-11-04", 1)] {
        temps.insert(day, t);
    }
    println!("in date order: {:?}", temps.values().collect::<Vec<_>>());
    println!("Nov 2-4: {:?}", temps.range("2026-11-02"..="2026-11-04").collect::<Vec<_>>());
    println!("first {:?}, last {:?}", temps.first_key_value(), temps.last_key_value());

    let ids: BTreeSet<u32> = [42, 7, 19, 88, 3, 64].into_iter().collect();
    println!("ids 10..=70: {:?}", ids.range(10..=70).collect::<Vec<_>>());

    let mut jobs = BinaryHeap::new();
    for (priority, name) in [(2, "send newsletter"), (9, "fix outage"), (5, "review PR"), (9, "call customer")] {
        jobs.push((priority, name));
    }
    while let Some((p, name)) = jobs.pop() {
        print!("[{p}] {name}; ");
    }
    println!();

    let prices = [12, 3, 45, 7, 30, 2, 18];
    let mut top3 = BinaryHeap::new();                       // min-heap of size 3
    for &p in &prices {
        top3.push(Reverse(p));
        if top3.len() > 3 {
            top3.pop();                                     // drop the smallest
        }
    }
    let mut best: Vec<i32> = top3.into_iter().map(|Reverse(p)| p).collect();
    best.sort_unstable_by(|a, b| b.cmp(a));
    println!("top 3 prices: {best:?}");
}