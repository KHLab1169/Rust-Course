use std::fs;

#[derive(Debug)]
enum AppError {
    NotFound,
}

fn load(path: &str) -> Result<String, AppError> {
    let text = fs::read_to_string(path)?;
    Ok(text)
}

fn main() {}