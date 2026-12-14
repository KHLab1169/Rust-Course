struct Words<'a> {
    text: &'a str,
}

impl<'a> Words<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        let t = self.text.trim_start();
        if t.is_empty() {
            return None;
        }
        let end = t.find(' ').unwrap_or(t.len());
        let (word, rest) = t.split_at(end);
        self.text = rest;
        Some(rest.trim_start())
    }
}

fn main() {
    let mut w = Words { text: "  borrow  checker rules " };
    while let Some(word) = w.next_word() {
        println!("[{word}]");
    }
}
