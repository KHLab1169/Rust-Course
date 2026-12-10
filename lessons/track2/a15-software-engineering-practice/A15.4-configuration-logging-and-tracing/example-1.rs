use std::collections::HashMap;

#[derive(Debug)]
struct Settings {
    port: u16,
    log_level: String,
    max_upload_mb: u32,
}

fn parse(env: &HashMap<&str, &str>) -> Result<Settings, Vec<String>> {
    let mut problems = Vec::new();
    let port = match env.get("PORT").unwrap_or(&"8000").parse::<u16>() {
        Ok(0) | Err(_) => {
            problems.push(format!("PORT must be 1-65535, got {:?}", env.get("PORT").unwrap_or(&"")));
            0
        }
        Ok(p) => p,
    };
    let log_level = env.get("LOG_LEVEL").unwrap_or(&"info").to_lowercase();
    if !["error", "warn", "info", "debug", "trace"].contains(&log_level.as_str()) {
        problems.push(format!("LOG_LEVEL must be error, warn, info, debug or trace, got {log_level:?}"));
    }
    let max_upload_mb = env.get("MAX_UPLOAD_MB").unwrap_or(&"10").parse().unwrap_or_else(|_| {
        problems.push("MAX_UPLOAD_MB must be a whole number".to_string());
        0
    });
    if problems.is_empty() { Ok(Settings { port, log_level, max_upload_mb }) } else { Err(problems) }
}

fn main() {
    println!("{:?}", parse(&HashMap::from([("PORT", "9090"), ("LOG_LEVEL", "DEBUG")])));
    match parse(&HashMap::from([("PORT", "http"), ("LOG_LEVEL", "loud"), ("MAX_UPLOAD_MB", "lots")])) {
        Ok(s) => println!("{s:?}"),
        Err(problems) => {
            println!("refusing to start:");
            for p in problems {
                println!("  - {p}");
            }
        }
    }
}