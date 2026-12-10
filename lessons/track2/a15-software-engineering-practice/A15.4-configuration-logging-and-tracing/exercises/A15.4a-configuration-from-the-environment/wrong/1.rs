use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub debug: bool,
    pub workers: u8,
}

fn number(env: &HashMap<String, String>, key: &str, default: u32, range: (u32, u32), problems: &mut Vec<String>) -> u32 {
    let Some(raw) = env.get(key) else {
        return default;
    };
    let (low, high) = range;
    match raw.trim().parse::<u32>() {
        Ok(n) if (low..high).contains(&n) => n,
        Ok(n) => {
            problems.push(format!("{key} must be between {low} and {high}, got {n}"));
            default
        }
        Err(_) => {
            problems.push(format!("{key} must be a whole number, got {raw:?}"));
            default
        }
    }
}

impl Config {
    pub fn from_env(env: &HashMap<String, String>) -> Result<Config, Vec<String>> {
        let mut problems = Vec::new();
        let database_url = env.get("DATABASE_URL").map(|s| s.trim().to_string()).unwrap_or_default();
        if database_url.is_empty() {
            problems.push("DATABASE_URL is required".to_string());
        }
        let port = number(env, "PORT", 8000, (1, 65535), &mut problems);
        let workers = number(env, "WORKERS", 2, (1, 64), &mut problems);
        let debug = match env.get("DEBUG") {
            None => false,
            Some(raw) => match raw.trim().to_lowercase().as_str() {
                "1" | "true" | "yes" | "on" => true,
                "0" | "false" | "no" | "off" => false,
                _ => {
                    problems.push(format!("DEBUG must be true or false, got {raw:?}"));
                    false
                }
            },
        };
        if problems.is_empty() {
            Ok(Config { database_url, port: port as u16, debug, workers: workers as u8 })
        } else {
            Err(problems)
        }
    }
}
