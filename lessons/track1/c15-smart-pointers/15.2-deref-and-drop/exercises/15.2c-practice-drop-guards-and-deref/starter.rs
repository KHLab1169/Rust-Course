use std::ops::Deref;

pub struct Guard<'a> {
    name: String,
    log: &'a mut Vec<String>,
}

impl<'a> Guard<'a> {
    pub fn new(name: &str, log: &'a mut Vec<String>) -> Guard<'a> {
        todo!()
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        todo!()
    }
}

pub struct Name(pub String);

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        todo!()
    }
}
