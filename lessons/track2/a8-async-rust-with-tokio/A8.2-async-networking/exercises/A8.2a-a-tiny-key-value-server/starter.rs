use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type Db = Arc<Mutex<HashMap<String, String>>>;

pub fn execute(db: &Db, line: &str) -> String {
    todo!()
}

fn main() {
    let db = Db::default();
    for line in ["SET lang rust", "GET lang", "DEL lang", "GET lang"] {
        println!("{line} -> {}", execute(&db, line));
    }
}
