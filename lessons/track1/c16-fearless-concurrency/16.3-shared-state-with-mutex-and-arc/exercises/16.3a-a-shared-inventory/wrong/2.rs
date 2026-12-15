use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn sell(stock: &Mutex<HashMap<String, u32>>, item: &str) -> bool {
    let mut s = stock.lock().unwrap();
    match s.get_mut(item) {
        Some(n) if *n > 0 => {
            *n -= 1;
            true
        }
        Some(_) => false,
        None => true,
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_below_zero() {
        let s = Mutex::new(HashMap::from([("x".to_string(), 1)]));
        assert!(sell(&s, "x"));
        assert!(!sell(&s, "x"));
        assert!(!sell(&s, "missing"));
    }
}
