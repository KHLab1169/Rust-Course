use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Pal {
    name: &'static str,
    strong: RefCell<Option<Rc<Pal>>>,
    weak: RefCell<Option<Weak<Pal>>>,
}

impl Drop for Pal {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

fn pal(name: &'static str) -> Rc<Pal> {
    Rc::new(Pal { name, strong: RefCell::new(None), weak: RefCell::new(None) })
}

fn link(a: &Rc<Pal>, b: &Rc<Pal>) {
    *a.strong.borrow_mut() = Some(Rc::clone(b));
    *b.weak.borrow_mut() = Some(Rc::downgrade(a)); // the back link is weak
}

fn main() {
    {
        let a = pal("leaky a");
        let b = pal("leaky b");
        *a.strong.borrow_mut() = Some(Rc::clone(&b));
        *b.strong.borrow_mut() = Some(Rc::clone(&a)); // cycle: never dropped
    }
    {
        let a = pal("fine a");
        let b = pal("fine b");
        link(&a, &b);
    }
    println!("end of main");
}
// Output: dropping fine a, dropping fine b, end of main
