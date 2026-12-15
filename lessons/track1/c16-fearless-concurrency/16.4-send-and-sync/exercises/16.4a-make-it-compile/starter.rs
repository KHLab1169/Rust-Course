use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

fn add_in_threads(start: i32) -> i32 {
    let shared = Rc::new(RefCell::new(start));
    let handles: Vec<_> = [5, 7]
        .into_iter()
        .map(|n| {
            let s = Rc::clone(&shared);
            thread::spawn(move || *s.borrow_mut() += n)
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    *shared.borrow()
}

fn main() {
    println!("{}", add_in_threads(5));
}
