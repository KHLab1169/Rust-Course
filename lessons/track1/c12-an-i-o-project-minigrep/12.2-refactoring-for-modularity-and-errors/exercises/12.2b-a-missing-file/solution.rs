use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = match fs::read_to_string(&config.file_path) {
        Ok(text) => text,
        Err(e) => return Err(Box::from(format!("cannot read {}: {e}", config.file_path))),
    };
    for line in contents.lines() {
        if line.contains(&config.query) {
            println!("{line}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_file() {
        let cfg = Config { query: "x".into(), file_path: "no_such_file.txt".into() };
        let err = run(cfg).unwrap_err().to_string();
        assert!(err.contains("no_such_file.txt"), "got: {err}");
    }
}