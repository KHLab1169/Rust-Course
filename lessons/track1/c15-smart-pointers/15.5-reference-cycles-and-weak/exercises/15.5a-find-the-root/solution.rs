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
    let mut current = Rc::clone(node);
    loop {
        let parent = current.parent.borrow().upgrade();
        match parent {
            Some(p) => current = p,
            None => return current.value,
        }
    }
}

fn main() {
    let root = new_node(1);
    let mid = new_node(2);
    let leaf = new_node(3);
    add_child(&root, &mid);
    add_child(&mid, &leaf);
    println!("root of leaf = {}", root_value(&leaf));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn climbs() {
        let r = new_node(10);
        let c = new_node(20);
        add_child(&r, &c);
        assert_eq!(root_value(&c), 10);
        assert_eq!(root_value(&r), 10);
    }
}