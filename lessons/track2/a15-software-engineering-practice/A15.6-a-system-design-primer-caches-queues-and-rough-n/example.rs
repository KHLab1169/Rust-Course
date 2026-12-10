use std::collections::HashMap;

struct Database {
    rows: HashMap<String, u32>,
    reads: u32,
}

impl Database {
    fn get(&mut self, key: &str) -> Option<u32> {
        self.reads += 1; // pretend this costs 40 ms
        self.rows.get(key).copied()
    }
}

struct Service {
    db: Database,
    cache: HashMap<String, u32>,
}

impl Service {
    fn shifts(&mut self, user: &str) -> Option<u32> {
        if let Some(&hit) = self.cache.get(user) {
            return Some(hit);
        }
        let value = self.db.get(user)?; // miss: ask the database, then remember the answer
        self.cache.insert(user.to_string(), value);
        Some(value)
    }

    fn set_shifts(&mut self, user: &str, value: u32) {
        self.db.rows.insert(user.to_string(), value);
        self.cache.remove(user); // invalidate, so the next read sees the new value
    }
}

fn main() {
    let db = Database { rows: HashMap::from([("ada".to_string(), 3)]), reads: 0 };
    let mut service = Service { db, cache: HashMap::new() };
    for _ in 0..100 {
        service.shifts("ada");
    }
    println!("100 reads, database reads: {}", service.db.reads);
    service.set_shifts("ada", 4);
    println!("after an update: {:?}, database reads: {}", service.shifts("ada"), service.db.reads);

    let (db_ms, cache_ms, hit_rate) = (40.0, 1.0, 0.9);
    let average = hit_rate * cache_ms + (1.0 - hit_rate) * (cache_ms + db_ms);
    println!("average read: {db_ms} ms without a cache, {average:.1} ms at a 90% hit rate");
}