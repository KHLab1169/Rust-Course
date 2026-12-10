use std::time::Duration;
use tokio::time::sleep;

async fn fetch_title(url: &str) -> String {
    sleep(Duration::from_millis(50)).await;      // pretend network wait
    format!("Title of {url}")
}

#[tokio::main]
async fn main() {
    let fut = fetch_title("https://rust-lang.org"); // nothing happens yet
    println!("future created");
    let title = fut.await;                          // now it runs
    println!("{title}");
}