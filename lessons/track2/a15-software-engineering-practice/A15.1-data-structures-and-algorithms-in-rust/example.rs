use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};

fn main() {
    // VecDeque: O(1) at both ends, so it is the queue.
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("build");
    queue.push_back("test");
    queue.push_front("urgent fix");
    println!("next job: {:?}", queue.pop_front());

    // BinaryHeap: always hands back the largest item, O(log n) per push and pop.
    let mut heap = BinaryHeap::from(vec![120, 85, 940, 230]);
    heap.push(1210);
    println!("slowest two: {:?} {:?}", heap.pop(), heap.pop());

    // HashMap: O(1) lookups by key, in no particular order.
    let mut hits: HashMap<&str, u32> = HashMap::new();
    for page in ["/", "/docs", "/", "/login", "/"] {
        *hits.entry(page).or_insert(0) += 1;
    }
    println!("hits on /: {}", hits["/"]);

    // BTreeMap: keys stay sorted, so range queries are cheap.
    let grades = BTreeMap::from([(55, "Dee"), (72, "Ada"), (88, "Grace"), (91, "Linus")]);
    let passed: Vec<_> = grades.range(70..90).map(|(score, name)| format!("{name} {score}")).collect();
    println!("between 70 and 89: {passed:?}");

    // A sorted Vec plus binary search is often the fastest lookup of all.
    let sorted = [3, 8, 15, 23, 42];
    println!("{:?} {:?}", sorted.binary_search(&23), sorted.binary_search(&9));
}