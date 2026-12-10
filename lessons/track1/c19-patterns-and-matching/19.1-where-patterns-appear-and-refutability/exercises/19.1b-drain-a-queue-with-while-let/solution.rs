use std::collections::VecDeque;

fn main() {
    let mut queue = VecDeque::from([("root".to_string(), 0)]);
    let mut order = Vec::new();
    while let Some((name, depth)) = queue.pop_front() {
        if depth < 2 {
            queue.push_back((format!("{name}.a"), depth + 1));
            queue.push_back((format!("{name}.b"), depth + 1));
        }
        order.push(name);
    }
    println!("{order:?}");
}