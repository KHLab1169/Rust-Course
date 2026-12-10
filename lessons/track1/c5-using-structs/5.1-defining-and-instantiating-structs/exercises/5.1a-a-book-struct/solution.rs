#[derive(Debug)]
struct Book {
    title: String,
    author: String,
    pages: u32,
}

fn main() {
    let a = Book {
        title: String::from("The Rust Programming Language"),
        author: String::from("Klabnik, Nichols, Krycho"),
        pages: 560,
    };
    let b = Book { title: String::from("Rust in Action"), author: String::from("McNamara"), pages: 456 };
    println!("{a:?}");
    println!("{b:#?}");
}