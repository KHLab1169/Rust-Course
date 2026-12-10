use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(5);
    let s = Rc::clone(&shared);
    // error[E0277]: `Rc<i32>` cannot be sent between threads safely
    let h = thread::spawn(move || println!("{s}"));
    h.join().unwrap();
}