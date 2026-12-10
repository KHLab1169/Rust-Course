use std::fs;

fn main() {
    let text = fs::read_to_string("settings.toml")?;
    println!("{text}");
}