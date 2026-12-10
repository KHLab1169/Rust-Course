use std::time::Duration;
use futures::future::join_all;
use tokio::time::{sleep, timeout};

async fn fetch(url: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{url}: 200 OK")
}

#[tokio::main]
async fn main() {
    let sites = [("a.example", 40), ("b.example", 10), ("c.example", 25)];
    let results = join_all(sites.iter().map(|&(u, ms)| fetch(u, ms))).await;
    println!("join_all, in input order: {results:?}");

    let winner = tokio::select! {
        r = fetch("mirror-eu", 30) => format!("eu won: {r}"),
        r = fetch("mirror-us", 10) => format!("us won: {r}"),
    };
    println!("{winner}");

    match timeout(Duration::from_millis(20), fetch("slow.example", 200)).await {
        Ok(r) => println!("got {r}"),
        Err(_) => println!("slow.example: gave up after 20 ms"),
    }
    match timeout(Duration::from_millis(100), fetch("fast.example", 5)).await {
        Ok(r) => println!("got {r}"),
        Err(_) => println!("timed out"),
    }
}