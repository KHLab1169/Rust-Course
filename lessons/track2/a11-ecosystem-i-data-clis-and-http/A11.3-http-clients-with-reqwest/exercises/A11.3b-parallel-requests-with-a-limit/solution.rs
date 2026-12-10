use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    let urls: Vec<String> = (200..210).map(|code| format!("https://httpbin.org/status/{code}")).collect();
    let results: Vec<_> = stream::iter(urls)
        .map(|url| {
            let client = client.clone(); // cheap: shares the connection pool
            async move {
                let status = client.get(&url).send().await.map(|r| r.status());
                (url, status)
            }
        })
        .buffer_unordered(3)
        .collect()
        .await;
    for (url, status) in results {
        match status {
            Ok(s) => println!("{s} {url}"),
            Err(e) => println!("ERR {url}: {e}"),
        }
    }
}