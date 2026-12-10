use std::collections::HashMap;
use std::fmt::Result;
use std::io::Result as IoResult;   // rename to avoid a clash
use std::io::{self, Write};         // nested paths

mod kitchen {
    pub fn cook() -> &'static str { "cooked" }
    pub mod staff {
        pub fn chef() -> String {
            format!("chef {}", super::cook())  // super = parent module
        }
    }
}

pub use crate::kitchen::staff::chef;  // re-export: callers can use chef directly

fn write_hi() -> IoResult<()> {
    io::stdout().write_all(b"hi\n")
}

fn fmt_ok() -> Result { Ok(()) }

fn main() {
    let mut scores = HashMap::new();
    scores.insert("blue", 10);
    println!("{} {:?}", chef(), scores.get("blue"));
    write_hi().unwrap();
    fmt_ok().unwrap();
}