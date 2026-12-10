fn make_greeting(name: String) -> String {
    format!("Hello, {name}!")
}

fn main() {
    let a = make_greeting(String::from("Ada"));
    let b = make_greeting(String::from("Linus"));
    println!("{a}\n{b}");
}