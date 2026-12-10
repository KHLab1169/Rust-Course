use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "kvlog", version, about = "A tiny log-structured key-value store")]
struct Cli {
    #[arg(long, default_value = "kvlog.data")]
    path: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd { Set { key: String, value: String }, Get { key: String }, Rm { key: String }, Compact, Stats }

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut kv = kvlog::KvStore::open(&cli.path)?;
    match cli.cmd {
        Cmd::Set { key, value } => kv.set(key.as_bytes(), value.as_bytes())?,
        Cmd::Get { key } => match kv.get(key.as_bytes())? {
            Some(v) => println!("{}", String::from_utf8_lossy(&v)),
            None => { eprintln!("key not found"); std::process::exit(1); }
        },
        Cmd::Rm { key } => if !kv.remove(key.as_bytes())? { eprintln!("key not found"); std::process::exit(1); },
        Cmd::Compact => kv.compact(&cli.path)?,
        Cmd::Stats => println!("{} keys, {} bytes on disk", kv.len(), std::fs::metadata(&cli.path)?.len()),
    }
    Ok(())
}