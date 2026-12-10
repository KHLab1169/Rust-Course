// src/lib.rs (shown in one file here)
use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        Ok(Config { query: args[1].clone(), file_path: args[2].clone() })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;
    for line in contents.lines() {
        if line.contains(&config.query) {
            println!("{line}");
        }
    }
    Ok(())
}

// src/main.rs
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            println!("Problem parsing arguments: {err}");
            std::process::exit(1);
        }
    };
    if let Err(e) = run(config) {
        println!("Application error: {e}");
        std::process::exit(1);
    }
}