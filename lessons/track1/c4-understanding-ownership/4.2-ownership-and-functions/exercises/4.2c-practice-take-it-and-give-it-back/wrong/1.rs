fn add_signature(mut text: String, name: &str) -> String {
    text.push_str("-- ");
    text.push_str(name);
    text
}
