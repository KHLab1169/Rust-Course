use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub debug: bool,
    pub workers: u8,
}

impl Config {
    pub fn from_env(env: &HashMap<String, String>) -> Result<Config, Vec<String>> {
        todo!()
    }
}
