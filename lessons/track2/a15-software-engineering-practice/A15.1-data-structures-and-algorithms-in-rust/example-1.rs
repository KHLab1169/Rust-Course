use std::collections::HashSet;
use std::time::Instant;

fn main() {
    let ids: Vec<u32> = (0..20_000).chain(0..5_000).collect(); // 5,000 duplicates

    let start = Instant::now();
    let mut seen_vec: Vec<u32> = Vec::new();
    let mut dupes_slow = 0;
    for &id in &ids {
        if seen_vec.contains(&id) {
            dupes_slow += 1; // contains scans the whole Vec: O(n) inside a loop
        } else {
            seen_vec.push(id);
        }
    }
    let slow = start.elapsed();

    let start = Instant::now();
    let mut seen_set = HashSet::new();
    let dupes_fast = ids.iter().filter(|&&id| !seen_set.insert(id)).count(); // insert is O(1)
    let fast = start.elapsed();

    println!("duplicates: {dupes_slow} {dupes_fast}");
    println!("HashSet version much faster: {}", slow > fast * 20);
}