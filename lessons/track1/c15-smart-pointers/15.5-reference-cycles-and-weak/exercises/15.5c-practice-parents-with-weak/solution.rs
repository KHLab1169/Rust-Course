use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Node {
    pub value: i32,
    pub parent: RefCell<Weak<Node>>,
    pub children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    pub fn new(value: i32) -> Rc<Node> {
        Rc::new(Node { value, parent: RefCell::new(Weak::new()), children: RefCell::new(Vec::new()) })
    }
}

pub fn add_child(parent: &Rc<Node>, value: i32) -> Rc<Node> {
    let child = Node::new(value);
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(&child));
    child
}

pub fn path_to_root(node: &Rc<Node>) -> Vec<i32> {
    let mut path = vec![node.value];
    let mut current = node.parent.borrow().upgrade();
    while let Some(n) = current {
        path.push(n.value);
        current = n.parent.borrow().upgrade();
    }
    path
}