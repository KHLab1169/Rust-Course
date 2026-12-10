use std::sync::{Arc, Mutex};
use std::thread;

fn add_in_threads(start: i32) -> i32 {
    let shared = Arc::new(Mutex::new(start));
    let handles: Vec<_> = [5, 7]
        .into_iter()
        .map(|n| {
            let s = Arc::clone(&shared);
            thread::spawn(move || *s.lock().unwrap() += n)
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total = *shared.lock().unwrap();
    total
}

fn main() {
    println!("{}", add_in_threads(5));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adds() {
        assert_eq!(add_in_threads(0), 12);
    }
}