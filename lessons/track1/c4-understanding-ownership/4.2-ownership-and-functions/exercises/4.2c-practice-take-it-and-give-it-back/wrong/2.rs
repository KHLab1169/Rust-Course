fn add_signature(mut text: String, name: &str) -> String {
    format!("{text}\n-- {name}")
}
