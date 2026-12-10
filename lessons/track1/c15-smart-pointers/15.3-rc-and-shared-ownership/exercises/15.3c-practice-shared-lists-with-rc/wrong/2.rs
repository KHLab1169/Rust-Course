use std::rc::Rc;

pub enum List {
    Cons(i32, Rc<List>),
    Nil,
}

pub fn prepend(value: i32, tail: &Rc<List>) -> Rc<List> {
    Rc::new(List::Cons(value, Rc::clone(tail)))
}

pub fn sum(list: &List) -> i32 {
    match list {
        List::Cons(v, rest) => v + sum(rest),
        List::Nil => 0,
    }
}

pub fn to_vec(list: &List) -> Vec<i32> {
    let mut out = Vec::new();
    let mut node = list;
    while let List::Cons(v, rest) = node {
        out.insert(0, *v);
        node = rest;
    }
    out
}
