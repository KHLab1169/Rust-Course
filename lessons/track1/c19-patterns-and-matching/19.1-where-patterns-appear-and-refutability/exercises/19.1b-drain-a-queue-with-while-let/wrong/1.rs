use std::collections::VecDeque;

fn process(max_depth: u32) -> Vec<String> {
    let mut queue = VecDeque::from([("root".to_string(), 0)]);
    let mut order = Vec::new();
    while let Some((name, depth)) = queue.pop_front() {
        if depth < max_depth {
            queue.push_front((format!("{name}.b"), depth + 1));
            queue.push_front((format!("{name}.a"), depth + 1));
        }
        order.push(name);
    }
    order
}

fn main() {
    println!("{:?}", process(2));
}
