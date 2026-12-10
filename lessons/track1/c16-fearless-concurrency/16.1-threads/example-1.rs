use std::thread;
use std::time::Duration;

fn main() {
    let handles: Vec<_> = (1..=3)
        .map(|id| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(30 * (4 - id)));
                id * id                                   // the thread's result
            })
        })
        .collect();
    let results: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("results in join order: {results:?}");

    let words = vec!["alpha", "beta", "gamma", "delta"];
    let owned = words.clone();
    let counter = thread::spawn(move || owned.iter().map(|w| w.len()).sum::<usize>());
    println!("letters: {}", counter.join().unwrap());

    let mut totals = [0u64; 2];
    let numbers: Vec<u64> = (1..=1000).collect();
    let (left, right) = numbers.split_at(500);
    let (t0, t1) = totals.split_at_mut(1);
    thread::scope(|s| {
        s.spawn(|| t0[0] = left.iter().sum());           // borrows locals: allowed in a scope
        s.spawn(|| t1[0] = right.iter().sum());
    });
    println!("sums {totals:?}, total {}", totals[0] + totals[1]);
    println!("words still usable here: {words:?}");
}