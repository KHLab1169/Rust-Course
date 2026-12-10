use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};
use std::thread;

static UNITS: LazyLock<HashMap<&'static str, u64>> = LazyLock::new(|| {
    HashMap::from([("KB", 1 << 10), ("MB", 1 << 20), ("GB", 1 << 30)]) // built on first use
});

fn main() {
    let cache: Arc<RwLock<HashMap<String, u64>>> = Arc::new(RwLock::new(HashMap::new()));
    cache.write().unwrap().insert("limit".into(), 5 * UNITS["MB"]);

    let readers: Vec<_> = (0..4).map(|i| {
        let cache = Arc::clone(&cache);
        thread::spawn(move || {
            let guard = cache.read().unwrap();          // many readers at once
            format!("reader {i} sees {:?}", guard.get("limit"))
        })
    }).collect();
    for r in readers { println!("{}", r.join().unwrap()); }
}