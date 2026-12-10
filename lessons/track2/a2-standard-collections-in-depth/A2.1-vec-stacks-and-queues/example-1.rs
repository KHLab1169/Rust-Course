use std::collections::VecDeque;

fn main() {
    let mut v = Vec::new();
    let mut growths = Vec::new();
    for i in 0..20 {
        let before = v.capacity();
        v.push(i);
        if v.capacity() != before {
            growths.push(v.capacity());
        }
    }
    println!("capacity grew at: {growths:?}");
    let prepared: Vec<u32> = Vec::with_capacity(1000);
    println!("with_capacity: len {} capacity {}", prepared.len(), prepared.capacity());

    let mut undo = vec!["type a", "type b", "delete"];
    while let Some(action) = undo.pop() {
        print!("undo {action:?}; ");
    }
    println!();

    let mut queue: VecDeque<&str> = VecDeque::from(["job1", "job2"]);
    queue.push_back("job3");
    queue.push_front("urgent");
    println!("served first: {:?}, then {:?}, left {:?}", queue.pop_front(), queue.pop_front(), queue);

    let mut readings = vec![3, 3, 7, -1, 7, 7, 12, -4, 12];
    readings.retain(|&r| r >= 0);
    readings.dedup();
    println!("cleaned: {readings:?}");
    let maxima: Vec<i32> = readings.windows(2).map(|w| w[0].max(w[1])).collect();
    println!("pairwise max: {maxima:?}, chunks: {:?}", readings.chunks(2).collect::<Vec<_>>());
    let mut sorted = readings.clone();
    sorted.sort_unstable();
    println!("binary_search(7) = {:?}, (8) = {:?}", sorted.binary_search(&7), sorted.binary_search(&8));
}