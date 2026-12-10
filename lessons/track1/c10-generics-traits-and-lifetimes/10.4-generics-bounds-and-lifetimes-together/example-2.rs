struct Labelled<'a, T> {
    label: &'a str,
    value: T,
}

impl<'a, T> Labelled<'a, T> {
    fn show(&self) -> String {
        format!("{}: {}", self.label, self.value)
    }
}

fn main() {
    let x = Labelled { label: "speed", value: 88 };
    println!("{}", x.show());
}