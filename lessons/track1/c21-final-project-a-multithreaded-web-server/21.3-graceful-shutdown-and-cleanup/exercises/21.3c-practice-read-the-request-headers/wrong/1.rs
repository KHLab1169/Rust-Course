use std::collections::HashMap;

pub fn parse_headers(raw: &str) -> Result<HashMap<String, String>, String> {
    let mut headers: HashMap<String, String> = HashMap::new();
    for line in raw.lines().skip(1) {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':').ok_or_else(|| format!("bad header: {line}"))?;
        let value = value.trim();
        headers
            .entry(name.trim().to_lowercase())
            .and_modify(|v| {
                v.push_str(", ");
                v.push_str(value);
            })
            .or_insert_with(|| value.to_string());
    }
    Ok(headers)
}
