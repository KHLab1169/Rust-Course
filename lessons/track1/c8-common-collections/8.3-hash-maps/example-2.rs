use std::collections::HashMap;

fn main() {
    let mut capitals = HashMap::new();
    let country = String::from("Canada");
    let city = String::from("Ottawa");
    capitals.insert(country, city);
    println!("{country}: {:?}", capitals.get("Canada"));
}