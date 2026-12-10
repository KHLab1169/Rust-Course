use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn is_send<T: Send>() {}
fn is_sync<T: Sync>() {}

struct Settings {
    name: String,
    limits: Vec<u32>,
}

fn main() {
    is_send::<Settings>();                    // auto-implemented: all fields are Send
    is_sync::<Settings>();
    is_send::<Arc<Mutex<Vec<u8>>>>();
    is_sync::<Arc<Mutex<Vec<u8>>>>();
    is_send::<RefCell<i32>>();                // Send, but not Sync
    // is_sync::<RefCell<i32>>();             // would not compile
    // is_send::<Rc<i32>>();                  // would not compile
    let _ = (Rc::new(1), RefCell::new(1));
    println!("Settings, Arc<Mutex<_>> and RefCell (Send only) all passed the checks");

    let shared = Arc::new(Mutex::new(Settings { name: "prod".into(), limits: vec![10, 20] }));
    let s = Arc::clone(&shared);
    std::thread::spawn(move || s.lock().unwrap().limits.push(30)).join().unwrap();
    let guard = shared.lock().unwrap();
    println!("{} limits: {:?}", guard.name, guard.limits);
}