use clap::{Parser, Subcommand};
use std::collections::BTreeMap;

#[derive(Parser, Debug)]
#[command(name = "kvlog", color = clap::ColorChoice::Never)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    Set { key: String, value: String },
    Get { key: String },
    Rm { key: String },
    Stats,
}

struct Store { map: BTreeMap<String, String>, file_bytes: u64, stale: u64 }

/// Returns (stdout, stderr, exit code) so the dispatch is testable.
fn run(store: &mut Store, cli: Cli) -> (String, String, u8) {
    match cli.cmd {
        Cmd::Set { key, value } => {
            let rec = 8 + key.len() as u64 + value.len() as u64;
            if let Some(old) = store.map.insert(key.clone(), value) { store.stale += 8 + key.len() as u64 + old.len() as u64; }
            store.file_bytes += rec;
            (String::new(), String::new(), 0)
        }
        Cmd::Get { key } => match store.map.get(&key) {
            Some(v) => (v.clone(), String::new(), 0),
            None => (String::new(), format!("kvlog: key {key:?} not found"), 1),
        },
        Cmd::Rm { key } => match store.map.remove(&key) {
            Some(_) => (String::new(), String::new(), 0),
            None => (String::new(), format!("kvlog: key {key:?} not found"), 1),
        },
        Cmd::Stats => {
            let pct = if store.file_bytes == 0 { 0 } else { 100 * store.stale / store.file_bytes };
            let hint = if pct > 50 { "  (run `kvlog compact`)" } else { "" };
            (format!("keys {}  file {} B  stale {} B ({pct}%){hint}", store.map.len(), store.file_bytes, store.stale), String::new(), 0)
        }
    }
}

fn main() {
    let mut store = Store { map: BTreeMap::new(), file_bytes: 0, stale: 0 };
    let script = ["set user:1 Ada", "set user:1 Ada_Lovelace", "set user:1 Countess", "get user:1", "get user:2", "rm user:2", "stats"];
    for line in script {
        let args = std::iter::once("kvlog").chain(line.split(' '));
        let (out, err, code) = run(&mut store, Cli::try_parse_from(args).unwrap());
        println!("$ kvlog {line:24} exit {code}  {}{}", out, if err.is_empty() { String::new() } else { format!("[stderr] {err}") });
    }
}