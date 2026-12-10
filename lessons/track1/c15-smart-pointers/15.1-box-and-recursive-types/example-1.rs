#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(value, rest) => value + rest.sum(),
            Nil => 0,
        }
    }
}

#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Node {
    fn new(value: i32) -> Self {
        Node { value, left: None, right: None }
    }
    fn insert(&mut self, value: i32) {
        let side = if value < self.value { &mut self.left } else { &mut self.right };
        match side {
            Some(child) => child.insert(value),
            None => *side = Some(Box::new(Node::new(value))),
        }
    }
    fn in_order(&self, out: &mut Vec<i32>) {
        if let Some(l) = &self.left { l.in_order(out); }
        out.push(self.value);
        if let Some(r) = &self.right { r.in_order(out); }
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{list:?} sums to {}", list.sum());

    let mut root = Node::new(50);
    for v in [30, 70, 20, 40, 60, 80, 35] {
        root.insert(v);
    }
    let mut sorted = Vec::new();
    root.in_order(&mut sorted);
    println!("in order: {sorted:?}");
    println!("a Box is {} bytes, an Option<Box<Node>> too: {}", std::mem::size_of::<Box<Node>>(), std::mem::size_of::<Option<Box<Node>>>());
}