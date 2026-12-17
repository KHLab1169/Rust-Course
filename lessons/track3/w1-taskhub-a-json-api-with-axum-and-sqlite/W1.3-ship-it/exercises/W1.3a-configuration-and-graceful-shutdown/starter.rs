#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub addr: String,
    pub db_path: String,
}

/// The settings, from environment variables or their defaults. `lookup` returns a variable's value;
/// in main it is |name| std::env::var(name).ok().
pub fn config_from(lookup: impl Fn(&str) -> Option<String>) -> Config {
    todo!()
}
