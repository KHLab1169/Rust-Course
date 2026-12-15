use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn sell(stock: &Mutex<HashMap<String, u32>>, item: &str) -> bool {
    todo!()
}

fn main() {
    let stock = Arc::new(Mutex::new(HashMap::from([("apple".to_string(), 5), ("pear".to_string(), 2)])));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let stock = Arc::clone(&stock);
            thread::spawn(move || (0..3).filter(|_| sell(&stock, "apple")).count())
        })
        .collect();
    let sold: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    println!("sold {sold} apples, stock now {:?}", stock.lock().unwrap());
}
