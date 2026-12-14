trait Summary {
    fn summarize(&self) -> String;
}

struct Email {
    from: String,
    subject: String,
}

impl Summary for Email {
    fn summarize(&self) -> String {
        todo!()
    }
}

fn digest<T: Summary>(items: &[T]) -> String {
    todo!()
}

fn main() {
    let inbox = vec![
        Email { from: String::from("Alice"), subject: String::from("Invoice received") },
        Email { from: String::from("GitHub"), subject: String::from("New star") },
    ];
    println!("{}", digest(&inbox));
}
