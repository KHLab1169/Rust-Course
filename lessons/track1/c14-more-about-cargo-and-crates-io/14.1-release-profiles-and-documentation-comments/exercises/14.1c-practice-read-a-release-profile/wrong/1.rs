use std::collections::HashMap;

pub fn release_settings(cargo_toml: &str) -> HashMap<String, String> {
    let mut settings = HashMap::new();
    let mut in_release = false;
    for line in cargo_toml.lines().map(str::trim) {
        if line.starts_with('[') {
            in_release = in_release || line == "[profile.release]";
            continue;
        }
        if !in_release || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            settings.insert(key.trim().to_string(), value.trim().trim_matches('"').to_string());
        }
    }
    settings
}
