use std::collections::{HashMap, HashSet};

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Cell { row: i32, col: i32 }

fn main() {
    let mut visits: HashMap<Cell, u32> = HashMap::new();
    for c in [Cell { row: 0, col: 0 }, Cell { row: 1, col: 2 }, Cell { row: 0, col: 0 }] {
        *visits.entry(c).or_insert(0) += 1;
    }
    println!("origin visited {} times", visits[&Cell { row: 0, col: 0 }]);

    let mon: HashSet<&str> = ["ana", "bo", "cy"].into();
    let tue: HashSet<&str> = ["bo", "cy", "dee"].into();
    let mut both: Vec<_> = mon.intersection(&tue).collect();
    both.sort();
    let mut either: Vec<_> = mon.union(&tue).collect();
    either.sort();
    println!("both days {both:?}, either {either:?}");
}