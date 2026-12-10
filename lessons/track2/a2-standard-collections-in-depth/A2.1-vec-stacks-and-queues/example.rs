use std::collections::VecDeque;

fn main() {
    let mut v: Vec<u32> = Vec::with_capacity(4);
    for i in 0..5 {
        v.push(i);
        println!("len {} capacity {}", v.len(), v.capacity());
    }

    let mut stack = vec!["a", "b"];
    stack.push("c");
    println!("pop: {:?}", stack.pop());

    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("first");
    queue.push_back("second");
    queue.push_front("urgent");
    println!("{:?} then {:?}", queue.pop_front(), queue);
}