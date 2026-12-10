use std::fmt::Debug;
use std::thread;

struct Parser<'src> { text: &'src str, pos: usize }

impl<'src> Parser<'src> {
    // The returned token borrows from the source text, not from the parser
    fn next_token(&mut self) -> Option<&'src str> {
        let rest = &self.text[self.pos..];
        let rest_trim = rest.trim_start();
        if rest_trim.is_empty() { return None; }
        let start = self.pos + (rest.len() - rest_trim.len());
        let end = rest_trim.find(' ').map(|i| start + i).unwrap_or(self.text.len());
        self.pos = end;
        Some(&self.text[start..end])
    }
}

// Owned data satisfies 'static: it contains no short-lived references
fn log_later<T: Debug + Send + 'static>(value: T) -> thread::JoinHandle<()> {
    thread::spawn(move || println!("later: {value:?}"))
}

fn main() {
    let src = String::from("let x = 42");
    let first;
    {
        let mut p = Parser { text: &src, pos: 0 };
        first = p.next_token();
        println!("{:?}", p.next_token());
    } // the parser is gone, but first still points into src
    println!("{first:?}");
    log_later(vec![1, 2, 3]).join().unwrap();
    log_later(String::from("owned strings are 'static")).join().unwrap();
}