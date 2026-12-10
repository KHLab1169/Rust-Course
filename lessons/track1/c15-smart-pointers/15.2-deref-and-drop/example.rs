use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> { MyBox(x) }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

struct Connection { name: String }
impl Drop for Connection {
    fn drop(&mut self) { println!("closing {}", self.name); }
}

fn hello(name: &str) { println!("Hello, {name}!"); }

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    assert_eq!(5, *y);                 // *y is *(y.deref())
    let m = MyBox::new(String::from("Rust"));
    hello(&m);                          // &MyBox<String> -> &String -> &str
    let c = Connection { name: "db".into() };
    let _d = Connection { name: "cache".into() };
    drop(c);                            // close early
    println!("end of main");
}