use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn hello(name: &str) -> String {
    format!("Hello, {name}!")
}

struct Connection(&'static str);

impl Drop for Connection {
    fn drop(&mut self) {
        println!("  closing connection {}", self.0);
    }
}

fn main() {
    let x = MyBox(5);
    println!("*x + 1 = {}", *x + 1);

    let name = MyBox(String::from("Rust"));
    println!("{}", hello(&name));            // &MyBox<String> -> &String -> &str
    println!("length via deref: {}", name.len());

    let _a = Connection("A");
    let b = Connection("B");
    let _c = Connection("C");
    println!("dropping B early");
    drop(b);
    println!("end of main");
}