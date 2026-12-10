use std::rc::Rc;

pub enum List {
    Cons(i32, Rc<List>),
    Nil,
}

pub fn prepend(value: i32, tail: &Rc<List>) -> Rc<List> {
    todo!()
}

pub fn sum(list: &List) -> i32 {
    todo!()
}

pub fn to_vec(list: &List) -> Vec<i32> {
    todo!()
}
