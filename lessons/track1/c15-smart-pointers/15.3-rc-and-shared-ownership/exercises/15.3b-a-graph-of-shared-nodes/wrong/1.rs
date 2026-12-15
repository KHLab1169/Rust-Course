use std::rc::Rc;

struct Node {
    name: &'static str,
    children: Vec<Rc<Node>>,
}

fn build() -> (Node, Rc<Node>) {
    let d = Rc::new(Node { name: "D", children: vec![] });
    let b = Rc::new(Node { name: "B", children: vec![Rc::clone(&d)] });
    let c = Rc::new(Node { name: "C", children: vec![Rc::new(Node { name: "D", children: vec![] })] });
    let a = Node { name: "A", children: vec![b, c] };
    (a, d)
}

fn names(n: &Node) -> Vec<&'static str> {
    let mut out = vec![n.name];
    for c in &n.children {
        out.extend(names(c));
    }
    out
}

fn main() {
    let (a, d) = build();
    println!("D is shared by {} owners", Rc::strong_count(&d));
    println!("{:?}", names(&a));
}
