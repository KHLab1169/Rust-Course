use std::fs;
use std::num::ParseIntError;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("cannot read the config file")]
    Io(#[from] std::io::Error),
    #[error("line {line}: expected a number")]
    BadNumber {
        line: usize,
        #[source]
        source: ParseIntError,
    },
    #[error("missing required key {0:?}")]
    Missing(&'static str),
}

pub fn load_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    for (i, line) in text.lines().enumerate() {
        if let Some(v) = line.strip_prefix("port=") {
            return v.trim().parse::<u16>().map_err(|source| ConfigError::BadNumber { line: i + 1, source });
        }
    }
    Err(ConfigError::Missing("port"))
}

fn chain(e: &dyn std::error::Error) -> String {
    let mut s = e.to_string();
    let mut cur = e.source();
    while let Some(c) = cur {
        s += &format!(": {c}");
        cur = c.source();
    }
    s
}

fn main() {
    fs::write("bad.cfg", "port=80a\n").unwrap();
    fs::write("empty.cfg", "host=x\n").unwrap();
    for path in ["bad.cfg", "empty.cfg", "nope.cfg"] {
        let e = load_port(path).unwrap_err();
        let retryable = matches!(e, ConfigError::Io(_));
        println!("{path}: {} (retryable: {retryable})", chain(&e));
    }
}