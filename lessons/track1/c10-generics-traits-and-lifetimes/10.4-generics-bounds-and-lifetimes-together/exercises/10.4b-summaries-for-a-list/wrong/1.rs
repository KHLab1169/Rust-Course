trait Summary {
    fn summarize(&self) -> String;
}

struct Email {
    from: String,
    subject: String,
}

impl Summary for Email {
    fn summarize(&self) -> String {
        format!("{}: {}", self.from, self.subject)
    }
}

fn digest<T: Summary>(items: &[T]) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&item.summarize());
        out.push('\n');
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
