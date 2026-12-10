use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TestRun {
    suite_name: String,
    #[serde(default)]
    retries: u32,
    tags: Option<Vec<String>>,
    result: Outcome,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
enum Outcome {
    Passed { duration_ms: u64 },
    Failed { reason: String },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = r#"{"suiteName":"login","result":{"status":"failed","reason":"timeout"}}"#;
    let run: TestRun = serde_json::from_str(json)?;
    println!("{run:?}");

    let ok = TestRun { suite_name: "pay".into(), retries: 1, tags: Some(vec!["smoke".into()]), result: Outcome::Passed { duration_ms: 420 } };
    println!("{}", serde_json::to_string(&ok)?);
    print!("{}", toml::to_string(&ok)?);
    Ok(())
}