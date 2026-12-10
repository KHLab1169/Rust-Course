use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node { name: name.to_string(), parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) })
}

fn main() {
    let leaf = node("leaf");
    println!("leaf's parent before: {:?}", leaf.parent.borrow().upgrade().map(|p| p.name.clone()));
    {
        let branch = node("branch");
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        branch.children.borrow_mut().push(Rc::clone(&leaf));

        println!("leaf's parent: {:?}", leaf.parent.borrow().upgrade().map(|p| p.name.clone()));
        println!("branch strong = {}, weak = {}", Rc::strong_count(&branch), Rc::weak_count(&branch));
        println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    }
    println!("after branch is dropped, leaf's parent: {:?}", leaf.parent.borrow().upgrade().map(|p| p.name.clone()));
    println!("leaf strong = {}", Rc::strong_count(&leaf));
}