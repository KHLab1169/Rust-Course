use std::time::Duration;
use tokio::time::{sleep, Instant};

async fn fetch_price(item: &str, ms: u64) -> u32 {
    println!("  start {item}");
    sleep(Duration::from_millis(ms)).await;       // pauses this task; the thread is free
    println!("  done  {item}");
    item.len() as u32 * 100
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let future = fetch_price("teapot", 50);
    println!("future created, nothing printed yet");
    let a = future.await;
    let b = fetch_price("cups", 50).await;
    println!("total {} after about {} ms (sequential)", a + b, start.elapsed().as_millis() / 50 * 50);
}