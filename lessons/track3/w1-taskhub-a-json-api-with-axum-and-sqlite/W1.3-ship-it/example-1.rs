use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug)]
struct Config { addr: SocketAddr, db: PathBuf, max_body_kb: u32 }

fn load<I: IntoIterator<Item = (String, String)>>(vars: I) -> Result<Config, String> {
    let env: HashMap<String, String> = vars.into_iter().filter(|(k, _)| k.starts_with("TASKHUB_")).collect();
    let get = |k: &str, default: &str| env.get(k).cloned().unwrap_or_else(|| default.to_string());
    let addr = get("TASKHUB_ADDR", "127.0.0.1:3000");
    let addr = addr.parse().map_err(|e| format!("TASKHUB_ADDR={addr:?} is not an address: {e}"))?;
    let max = get("TASKHUB_MAX_BODY_KB", "64");
    let max_body_kb: u32 = max.parse().map_err(|_| format!("TASKHUB_MAX_BODY_KB={max:?} must be a whole number"))?;
    if !(1..=10_240).contains(&max_body_kb) {
        return Err(format!("TASKHUB_MAX_BODY_KB must be between 1 and 10240, got {max_body_kb}"));
    }
    Ok(Config { addr, db: get("TASKHUB_DB", "taskhub.db").into(), max_body_kb })
}

fn vars(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn main() {
    println!("{:?}", load(vars(&[])));
    println!("{:?}", load(vars(&[("TASKHUB_ADDR", "0.0.0.0:8080"), ("TASKHUB_DB", "/data/taskhub.db"), ("PATH", "/usr/bin")])));
    println!("{:?}", load(vars(&[("TASKHUB_ADDR", "localhost:http")])));
    println!("{:?}", load(vars(&[("TASKHUB_MAX_BODY_KB", "0")])));
    // in main: let config = load(std::env::vars()).unwrap_or_else(|e| { eprintln!("config error: {e}"); std::process::exit(2) });
}