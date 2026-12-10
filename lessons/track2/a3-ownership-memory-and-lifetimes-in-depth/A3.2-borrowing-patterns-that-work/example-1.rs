use std::borrow::Cow;
use std::mem;

struct Inbox {
    messages: Vec<String>,
    archived: Vec<String>,
    max_len: usize,
}

impl Inbox {
    fn truncate_long(&mut self) {
        let Inbox { messages, max_len, .. } = self;           // disjoint field borrows
        for m in messages.iter_mut() {
            if m.len() > *max_len {
                m.truncate(*max_len);
                m.push('…');
            }
        }
    }

    fn archive_all(&mut self) -> usize {
        let taken = mem::take(&mut self.messages);            // leaves an empty Vec behind
        let n = taken.len();
        self.archived.extend(taken);
        n
    }
}

fn escape_html(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>', '&']) {
        return Cow::Borrowed(input);                          // no allocation
    }
    Cow::Owned(input.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
}

fn main() {
    let mut inbox = Inbox { messages: vec!["hi".into(), "a very long message about Rust".into()], archived: vec![], max_len: 10 };
    inbox.truncate_long();
    println!("{:?}", inbox.messages);
    println!("archived {}, inbox now {:?}, archive {:?}", inbox.archive_all(), inbox.messages, inbox.archived);

    let mut state = String::from("draft");
    let old = mem::replace(&mut state, String::from("published"));
    println!("state went from {old} to {state}");

    for s in ["plain text", "<b>bold</b> & more"] {
        let out = escape_html(s);
        println!("{:24} borrowed? {:5} -> {out}", s, matches!(out, Cow::Borrowed(_)));
    }
}