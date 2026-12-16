use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

struct Config {
    log_level: String,
}

fn set_level(cfg: &RwLock<Config>, level: &str) {
    todo!()
}

fn read_levels(cfg: &RwLock<Config>, times: usize, mut show: impl FnMut(&str)) {
    todo!()
}

fn start_readers(cfg: &Arc<RwLock<Config>>, readers: usize, times: usize) -> Vec<thread::JoinHandle<Vec<String>>> {
    todo!()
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
