use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

struct Config {
    log_level: String,
}

fn set_level(cfg: &RwLock<Config>, level: &str) {
    let mut current = cfg.read().unwrap().log_level.clone();
    current.replace_range(.., level);
}

fn read_levels(cfg: &RwLock<Config>, times: usize, mut show: impl FnMut(&str)) {
    for _ in 0..times {
        let level = cfg.read().unwrap().log_level.clone(); // the guard is dropped here
        show(&level);
    }
}

fn start_readers(cfg: &Arc<RwLock<Config>>, readers: usize, times: usize) -> Vec<thread::JoinHandle<Vec<String>>> {
    (0..readers)
        .map(|i| {
            let cfg = Arc::clone(cfg);
            thread::spawn(move || {
                let mut seen = Vec::new();
                read_levels(&cfg, times, |level| {
                    println!("reader {i}: {level}");
                    seen.push(level.to_string());
                    thread::sleep(Duration::from_millis(10));
                });
                seen
            })
        })
        .collect()
}

fn main() {
    let cfg = Arc::new(RwLock::new(Config { log_level: "info".into() }));
    let readers = start_readers(&cfg, 3, 3);
    thread::sleep(Duration::from_millis(15));
    set_level(&cfg, "debug");
    for reader in readers {
        println!("{:?}", reader.join().unwrap());
    }
}
