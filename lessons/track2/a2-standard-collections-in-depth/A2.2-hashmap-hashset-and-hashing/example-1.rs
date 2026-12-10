use std::collections::{HashMap, HashSet};

fn sorted<'a>(items: impl Iterator<Item = &'a &'a str>) -> Vec<&'a str> {
    let mut v: Vec<&str> = items.copied().collect();
    v.sort();
    v
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Seat {
    row: char,
    number: u8,
}

fn main() {
    let mut booked: HashMap<Seat, &str> = HashMap::new();
    booked.insert(Seat { row: 'A', number: 1 }, "ada");
    booked.insert(Seat { row: 'A', number: 2 }, "ben");
    let wanted = Seat { row: 'A', number: 2 };
    println!("A2 booked by {:?}, B1 by {:?}", booked.get(&wanted), booked.get(&Seat { row: 'B', number: 1 }));

    let python: HashSet<&str> = ["ada", "ben", "cy", "dee"].into_iter().collect();
    let rust: HashSet<&str> = ["cy", "dee", "eve"].into_iter().collect();
    println!("both: {:?}", sorted(python.intersection(&rust)));
    println!("either: {:?}", sorted(python.union(&rust)));
    println!("python only: {:?}", sorted(python.difference(&rust)));
    println!("exactly one: {:?}", sorted(python.symmetric_difference(&rust)));
    let core: HashSet<&str> = ["cy"].into_iter().collect();
    println!("core is subset of rust: {}", core.is_subset(&rust));

    let mut seen = HashSet::new();
    let emails = ["a@x.com", "b@x.com", "a@x.com", "c@x.com", "b@x.com"];
    let duplicates: Vec<&str> = emails.iter().filter(|e| !seen.insert(**e)).copied().collect();
    println!("duplicates: {duplicates:?}, unique count {}", seen.len());

    let mut seats: Vec<&Seat> = booked.keys().collect();
    seats.sort();
    println!("seats in a stable order: {seats:?}");
}