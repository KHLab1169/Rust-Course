pub fn workspace_members(cargo_toml: &str) -> Vec<String> {
    let Some(start) = cargo_toml.find("[workspace]") else {
        return Vec::new();
    };
    let section = &cargo_toml[start + "[workspace]".len()..];
    let section = section.split("\n[").next().unwrap_or("");
    let Some(m) = section.find("members") else {
        return Vec::new();
    };
    let after = &section[m..];
    let (Some(open), Some(close)) = (after.find('['), after.find(']')) else {
        return Vec::new();
    };
    after[open + 1..close]
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.contains(' '))
        .map(String::from)
        .collect()
}
