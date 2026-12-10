pub fn longest_line<'a>(text: &'a str, default: &'a str) -> &'a str {
    todo!()
}

pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        todo!()
    }

    pub fn next_word(&mut self) -> Option<&'a str> {
        todo!()
    }
}
