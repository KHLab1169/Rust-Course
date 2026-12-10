use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

pub fn run(config: &Config) -> Result<Vec<String>, String> {
    let contents = match fs::read_to_string(&config.file_path) {
        Ok(text) => text,
        Err(e) => return Err(format!("could not read: {e}")),
    };
    let mut found = Vec::new();
    for line in contents.lines() {
        if line.contains(&config.query) {
            found.push(line.to_string());
        }
    }
    Ok(found)
}
