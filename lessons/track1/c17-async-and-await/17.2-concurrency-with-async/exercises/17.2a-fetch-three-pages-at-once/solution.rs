use std::time::{Duration, Instant};

async fn fake_fetch(url: &str, ms: u64) -> usize {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    url.len() * 100
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(
        fake_fetch("https://a.example", 300),
        fake_fetch("https://b.example", 100),
        fake_fetch("https://c.example", 200),
    );
    println!("{a} {b} {c} in {:?} (about 300 ms, not 600)", start.elapsed());
}