use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Config {
    app_name: String,
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    admins: Vec<String>,
    database: Database,
}

#[derive(Debug, Serialize, Deserialize)]
struct Database {
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pool: Option<u32>,
}

fn default_port() -> u16 { 8080 }

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Payment {
    Card { last4: String },
    Cash,
    GiftCard { code: String, balance_cents: u32 },
}

fn main() {
    let toml_text = r#"
appName = "bookshop"
admins = ["ada"]

[database]
url = "sqlite://shop.db"
"#;
    let cfg: Config = toml::from_str(toml_text).unwrap();
    println!("from TOML: {cfg:?}");
    println!("as JSON:\n{}", serde_json::to_string_pretty(&cfg).unwrap());

    let payments: Vec<Payment> = serde_json::from_str(r#"[{"type":"card","last4":"4242"},{"type":"cash"},{"type":"gift_card","code":"XMAS","balance_cents":2500}]"#).unwrap();
    println!("payments: {payments:?}");
    println!("back to JSON: {}", serde_json::to_string(&payments[2]).unwrap());
}