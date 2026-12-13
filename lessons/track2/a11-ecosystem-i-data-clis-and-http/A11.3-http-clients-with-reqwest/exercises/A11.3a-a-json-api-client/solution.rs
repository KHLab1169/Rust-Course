use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct Echo {
    args: HashMap<String, String>,
    headers: HashMap<String, String>,
}

async fn whoami(student: &str) -> Result<(String, String), reqwest::Error> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
    let echo: Echo = client
        .get("https://httpbin.org/get")
        .query(&[("course", "rust")])
        .header("X-Student", student)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok((
        echo.args.get("course").cloned().unwrap_or_default(),
        echo.headers.get("X-Student").cloned().unwrap_or_default(),
    ))
}

#[tokio::main]
async fn main() {
    match whoami("noor").await {
        Ok((course, who)) => println!("server saw course={course}, student={who}"),
        Err(e) if e.is_timeout() => eprintln!("timed out"),
        Err(e) => eprintln!("request failed: {e}"),
    }
}