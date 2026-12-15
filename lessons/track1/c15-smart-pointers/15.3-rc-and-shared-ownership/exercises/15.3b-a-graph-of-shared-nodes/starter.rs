use std::rc::Rc;

struct Node {
    name: &'static str,
    children: Vec<Rc<Node>>,
}

fn build() -> (Node, Rc<Node>) {
    todo!()
}

fn names(n: &Node) -> Vec<&'static str> {
    todo!()
}

fn main() {
    let (a, d) = build();
    println!("D is shared by {} owners", Rc::strong_count(&d));
    println!("{:?}", names(&a));
}
