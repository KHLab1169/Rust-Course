use std::rc::Rc;

struct Node {
    name: &'static str,
    children: Vec<Rc<Node>>,
}

fn walk(n: &Node, depth: usize) {
    println!("{}{}", "  ".repeat(depth), n.name);
    for c in &n.children {
        walk(c, depth + 1);
    }
}

fn main() {
    let d = Rc::new(Node { name: "D", children: vec![] });
    let b = Rc::new(Node { name: "B", children: vec![Rc::clone(&d)] });
    let c = Rc::new(Node { name: "C", children: vec![Rc::clone(&d)] });
    let a = Node { name: "A", children: vec![b, c] };
    println!("D is shared by {} owners", Rc::strong_count(&d));
    walk(&a, 0);
}