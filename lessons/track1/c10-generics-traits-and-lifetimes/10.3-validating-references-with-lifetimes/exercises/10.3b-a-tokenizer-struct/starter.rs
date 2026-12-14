struct Words<'a> {
    text: &'a str,
}

impl<'a> Words<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        todo!()
    }
}

fn main() {
    let mut w = Words { text: "  borrow  checker rules " };
    while let Some(word) = w.next_word() {
        println!("[{word}]");
    }
}
