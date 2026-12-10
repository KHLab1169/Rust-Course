#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn insert(slot: &mut Option<Box<Node>>, value: i32) {
    match slot {
        None => *slot = Some(Box::new(Node { value, left: None, right: None })),
        Some(node) if value < node.value => insert(&mut node.left, value),
        Some(node) if value > node.value => insert(&mut node.right, value),
        Some(_) => {} // already there
    }
}

fn in_order(slot: &Option<Box<Node>>, out: &mut Vec<i32>) {
    if let Some(node) = slot {
        in_order(&node.left, out);
        out.push(node.value);
        in_order(&node.right, out);
    }
}

fn height(slot: &Option<Box<Node>>) -> usize {
    slot.as_ref().map_or(0, |n| 1 + height(&n.left).max(height(&n.right)))
}

fn main() {
    let mut root = None;
    for v in [50, 30, 70, 20, 40, 60, 80, 30] {
        insert(&mut root, v);
    }
    let mut sorted = Vec::new();
    in_order(&root, &mut sorted);
    println!("{sorted:?} height {}", height(&root));

    let mut chain = None;
    for v in 1..=7 {
        insert(&mut chain, v);
    }
    println!("sorted inserts make a chain of height {}", height(&chain));
}