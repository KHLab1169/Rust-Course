use std::{error::Error, fmt, fs, io, num::ParseIntError};

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    MissingKey(&'static str),
    BadPort(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(_) => write!(f, "could not read the config file"),
            ConfigError::MissingKey(k) => write!(f, "missing key `{k}`"),
            ConfigError::BadPort(_) => write!(f, "port is not a number"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::BadPort(e) => Some(e),
            ConfigError::MissingKey(_) => None,
        }
    }
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self { ConfigError::Io(e) }
}
impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self { ConfigError::BadPort(e) }
}

fn load_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;          // io::Error -> ConfigError
    let line = text.lines().find(|l| l.starts_with("port="))
        .ok_or(ConfigError::MissingKey("port"))?;
    Ok(line["port=".len()..].trim().parse()?)       // ParseIntError -> ConfigError
}

fn main() {
    fs::write("app.cfg", "port=80x\n").unwrap();
    match load_port("app.cfg") {
        Ok(p) => println!("port {p}"),
        Err(e) => println!("error: {e} (cause: {})", e.source().map(|s| s.to_string()).unwrap_or_default()),
    }
    fs::remove_file("app.cfg").unwrap();
}