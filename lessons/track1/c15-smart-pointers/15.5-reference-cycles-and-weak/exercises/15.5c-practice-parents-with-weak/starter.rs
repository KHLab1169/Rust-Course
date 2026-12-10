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
    todo!()
}

pub fn path_to_root(node: &Rc<Node>) -> Vec<i32> {
    todo!()
}
