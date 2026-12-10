use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn values(list: &List) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = list;
    while let Cons(v, next) = cur {
        out.push(*v);
        cur = next;
    }
    out
}

fn main() {
    let shared = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("count after creating shared = {}", Rc::strong_count(&shared));
    let b = Cons(3, Rc::clone(&shared));
    println!("count after b = {}", Rc::strong_count(&shared));
    {
        let c = Cons(4, Rc::clone(&shared));
        println!("count after c = {}", Rc::strong_count(&shared));
        println!("b = {:?}, c = {:?}", values(&b), values(&c));
    }
    println!("count after c goes out of scope = {}", Rc::strong_count(&shared));
    println!("same allocation? {}", matches!(&b, Cons(_, rest) if Rc::ptr_eq(rest, &shared)));
}