use std::borrow::Cow;
use std::mem;

struct Buffer { lines: Vec<String>, flushed: usize }

impl Buffer {
    fn flush(&mut self) -> Vec<String> {
        self.flushed += self.lines.len();     // split borrow: two different fields
        mem::take(&mut self.lines)            // move out, leave an empty Vec behind
    }
}

fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        Cow::Owned(input.replace('\t', "    "))   // allocate only when needed
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    let mut b = Buffer { lines: vec!["a".into(), "b".into()], flushed: 0 };
    let out = b.flush();
    println!("{out:?}, buffer now {:?}, flushed {}", b.lines, b.flushed);

    let mut state = String::from("draft");
    let old = mem::replace(&mut state, String::from("published"));
    println!("{old} -> {state}");

    for s in ["no tabs", "one\ttab"] {
        let n = normalize(s);
        println!("{n:?} owned={}", matches!(n, Cow::Owned(_)));
    }
}