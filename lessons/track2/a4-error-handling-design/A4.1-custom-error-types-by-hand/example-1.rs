use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    BadNumber { line: usize, source: ParseIntError },
    Missing(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Io(_) => write!(f, "cannot read the config file"),
            ConfigError::BadNumber { line, .. } => write!(f, "line {line}: expected a number"),
            ConfigError::Missing(key) => write!(f, "missing required key {key:?}"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::BadNumber { source, .. } => Some(source),
            ConfigError::Missing(_) => None,
        }
    }
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

fn load_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;                            // io::Error -> ConfigError via From
    for (i, line) in text.lines().enumerate() {
        if let Some(value) = line.strip_prefix("port=") {
            let n: u32 = value.trim().parse().map_err(|source| ConfigError::BadNumber { line: i + 1, source })?;
            return Ok(n as u16);
        }
    }
    Err(ConfigError::Missing("port"))
}

fn report(e: &dyn Error) -> String {
    let mut msg = e.to_string();
    let mut cur = e.source();
    while let Some(cause) = cur {
        msg.push_str(&format!(": {cause}"));
        cur = cause.source();
    }
    msg
}

fn main() {
    fs::write("good.cfg", "host=localhost\nport=8080\n").unwrap();
    fs::write("bad.cfg", "host=localhost\nport=80a\n").unwrap();
    fs::write("empty.cfg", "host=localhost\n").unwrap();
    for path in ["good.cfg", "bad.cfg", "empty.cfg", "nope.cfg"] {
        match load_port(path) {
            Ok(p) => println!("{path}: port {p}"),
            Err(e) => {
                let kind = match &e { ConfigError::Io(_) => "io", ConfigError::BadNumber { .. } => "parse", ConfigError::Missing(_) => "missing" };
                println!("{path}: [{kind}] {}", report(&e));
            }
        }
    }
}