trait Summary {
    fn summarize(&self) -> String;
}

struct Email {
    from: String,
    subject: String,
}

impl Summary for Email {
    fn summarize(&self) -> String {
        format!("{} - {}", self.from, self.subject)
    }
}

fn digest<T: Summary>(items: &[T]) -> String {
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&item.summarize());
    }
    out
}

fn main() {
    let inbox = vec![
        Email { from: String::from("Alice"), subject: String::from("Invoice received") },
        Email { from: String::from("GitHub"), subject: String::from("New star") },
    ];
    println!("{}", digest(&inbox));
}
