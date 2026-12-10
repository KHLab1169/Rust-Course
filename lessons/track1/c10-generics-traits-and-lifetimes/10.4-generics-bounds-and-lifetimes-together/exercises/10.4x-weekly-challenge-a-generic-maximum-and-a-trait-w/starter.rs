pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    todo!()
}

pub trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        todo!()
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Robot {
    pub model: String,
}

impl Describe for Dog {
    fn name(&self) -> String {
        todo!()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        todo!()
    }
}
