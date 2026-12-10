use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

fn shortest(graph: &BTreeMap<&str, Vec<(&str, u32)>>, start: &str) -> BTreeMap<String, u32> {
    let mut dist: BTreeMap<String, u32> = BTreeMap::new();
    let mut heap = BinaryHeap::from([Reverse((0u32, start.to_string()))]);
    while let Some(Reverse((d, node))) = heap.pop() {
        if dist.contains_key(&node) {
            continue;                                      // already settled with a shorter path
        }
        dist.insert(node.clone(), d);
        for &(next, w) in graph.get(node.as_str()).into_iter().flatten() {
            if !dist.contains_key(next) {
                heap.push(Reverse((d + w, next.to_string())));
            }
        }
    }
    dist
}

fn main() {
    let graph = BTreeMap::from([
        ("Montréal", vec![("Ottawa", 200), ("Québec", 250), ("Toronto", 540)]),
        ("Ottawa", vec![("Toronto", 450), ("Kingston", 200)]),
        ("Kingston", vec![("Toronto", 260)]),
        ("Québec", vec![]),
        ("Toronto", vec![]),
    ]);
    for (city, km) in shortest(&graph, "Montréal") {
        println!("{city:9} {km:>4} km");
    }
}