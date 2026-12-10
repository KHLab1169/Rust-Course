use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

struct Config {
    log_level: String,
}

fn main() {
    let cfg = Arc::new(RwLock::new(Config { log_level: "info".into() }));
    let readers: Vec<_> = (0..3)
        .map(|i| {
            let cfg = Arc::clone(&cfg);
            thread::spawn(move || {
                for _ in 0..3 {
                    let level = cfg.read().unwrap().log_level.clone(); // guard dropped here
                    println!("reader {i}: {level}");
                    thread::sleep(Duration::from_millis(10));
                }
            })
        })
        .collect();
    thread::sleep(Duration::from_millis(15));
    cfg.write().unwrap().log_level = "debug".into();
    for r in readers {
        r.join().unwrap();
    }
}