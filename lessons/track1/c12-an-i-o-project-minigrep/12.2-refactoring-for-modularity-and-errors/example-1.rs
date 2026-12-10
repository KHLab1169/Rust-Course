use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments (usage: minigrep QUERY FILE)");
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

fn main_with(args: &[&str]) -> i32 {
    let mut owned: Vec<String> = Vec::new();
    for a in args {
        owned.push(a.to_string());               // real main gets Strings from env::args()
    }
    let args = owned;
    let config = match Config::build(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            return 1;                                        // real main: process::exit(1)
        }
    };
    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        return 1;
    }
    0
}

fn main() {
    fs::write("poem.txt", "Then there's a pair of us\nHow dreary to be somebody!\n").unwrap();
    for args in [vec!["minigrep", "dreary", "poem.txt"], vec!["minigrep", "dreary"], vec!["minigrep", "x", "missing.txt"]] {
        println!("$ {}", args.join(" "));
        println!("  exit code {}", main_with(&args));
    }
}