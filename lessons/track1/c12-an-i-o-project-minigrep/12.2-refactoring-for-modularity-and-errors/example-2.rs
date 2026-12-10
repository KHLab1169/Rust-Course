use std::process;

struct Config {
    query: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("missing QUERY");
        }
        Ok(Config { query: args[1].clone() })
    }
}

fn main() {
    let args: Vec<String> = vec!["minigrep".to_string(), "rust".to_string()];
    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            process::exit(1);
        }
    };
    println!("searching for {:?}", config.query);
}