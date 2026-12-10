use std::ops::Deref;

pub struct Guard<'a> {
    name: String,
    log: &'a mut Vec<String>,
}

impl<'a> Guard<'a> {
    pub fn new(name: &str, log: &'a mut Vec<String>) -> Guard<'a> {
        log.push(format!("start {name}"));
        Guard { name: name.to_string(), log }
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.push(format!("start {}", self.name));
    }
}

pub struct Name(pub String);

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}
