use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn new_node(value: i32) -> Rc<Node> {
    Rc::new(Node { value, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) })
}

fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn root_value(node: &Rc<Node>) -> i32 {
    todo!()
}

fn main() {
    let root = new_node(1);
    let mid = new_node(2);
    let leaf = new_node(3);
    add_child(&root, &mid);
    add_child(&mid, &leaf);
    println!("root of leaf = {}", root_value(&leaf));
}
