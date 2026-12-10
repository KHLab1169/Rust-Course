use std::cell::RefCell;
use std::rc::Rc;

struct Person {
    name: &'static str,
    friend: RefCell<Option<Rc<Person>>>,
}

impl Drop for Person {
    fn drop(&mut self) {
        println!("  freeing {}", self.name);
    }
}

fn main() {
    {
        let ada = Rc::new(Person { name: "Ada", friend: RefCell::new(None) });
        println!("no cycle: Ada alone");
        let _ = ada;
    }
    {
        let ben = Rc::new(Person { name: "Ben", friend: RefCell::new(None) });
        let cy = Rc::new(Person { name: "Cy", friend: RefCell::new(None) });
        *ben.friend.borrow_mut() = Some(Rc::clone(&cy));
        *cy.friend.borrow_mut() = Some(Rc::clone(&ben));
        println!("cycle: Ben strong = {}, Cy strong = {}", Rc::strong_count(&ben), Rc::strong_count(&cy));
    }
    println!("end of main: Ben and Cy were never freed (a leak)");
}