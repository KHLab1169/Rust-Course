use std::cell::Cell;
use std::sync::{Arc, Mutex};

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    assert_send::<i32>();
    assert_sync::<i32>();
    assert_send::<String>();
    assert_sync::<String>();
    assert_send::<Vec<u8>>();
    assert_sync::<Vec<u8>>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();
    assert_send::<Cell<i32>>(); // Cell can move to another thread...
    // assert_sync::<Cell<i32>>(); // ...but not be shared: changes are not synchronised
    // assert_send::<std::rc::Rc<i32>>(); // Rc's count is not atomic, so two threads could corrupt it
    // assert_sync::<std::rc::Rc<i32>>(); // the same: cloning through a shared &Rc changes the count
    println!("all remaining checks compiled");
}