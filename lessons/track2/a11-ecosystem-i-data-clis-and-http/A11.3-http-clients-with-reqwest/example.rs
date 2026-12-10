use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    published_at: String,
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let client = reqwest::Client::builder()
        .user_agent("rust-course-example")
        .timeout(Duration::from_secs(10))
        .build()?;
    let latest: Release = client
        .get("https://api.github.com/repos/rust-lang/rust/releases/latest")
        .send()
        .await?
        .error_for_status()?        // turn 4xx/5xx into an Err
        .json()
        .await?;
    println!("Rust {} published {}", latest.tag_name, latest.published_at);
    Ok(())
}