use std::{fs, io, num::ParseIntError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] io::Error),
    #[error("missing key `{0}`")]
    MissingKey(&'static str),
    #[error("port is not a number")]
    BadPort(#[from] ParseIntError),
}

pub fn load_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    let line = text.lines().find(|l| l.starts_with("port=")).ok_or(ConfigError::MissingKey("port"))?;
    Ok(line["port=".len()..].trim().parse()?)
}

fn main() {
    println!("{}", load_port("does-not-exist.cfg").unwrap_err());
}