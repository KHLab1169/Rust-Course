use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Item {
    name: String,
    price_cents: u32,
    tags: Option<Vec<String>>,
}

fn main() {
    let cases = [
        r#"{"name": "tea", "price_cents": 450}"#,
        r#"{"name": "tea"}"#,
        r#"{"name": "tea", "price_cents": -5}"#,
        r#"{"name": "tea", "price_cents": 450, "colour": "green"}"#,
        r#"{"name": "tea", "price_cents": 450,"#,
    ];
    for text in cases {
        match serde_json::from_str::<Item>(text) {
            Ok(item) => println!("ok:    {item:?}"),
            Err(e) => println!("error: {e}"),
        }
    }
    let any: serde_json::Value = serde_json::from_str(r#"{"stock": {"tea": [5, 3]}}"#).unwrap();
    println!("dynamic access: {}", any["stock"]["tea"][1]);
}