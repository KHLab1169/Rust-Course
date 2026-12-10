// Cargo.toml: clap = { version = "4", features = ["derive"] }
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Clone, ValueEnum)]
enum Format {
    Text,
    Json,
}

/// Search files for a pattern.
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// The text to look for
    query: String,
    /// Files to search
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    /// Ignore upper and lower case
    #[arg(short, long)]
    ignore_case: bool,
    /// Output format
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

fn main() {
    let args = Args::parse();
    println!("searching {} file(s) for {:?}", args.paths.len(), args.query);
}