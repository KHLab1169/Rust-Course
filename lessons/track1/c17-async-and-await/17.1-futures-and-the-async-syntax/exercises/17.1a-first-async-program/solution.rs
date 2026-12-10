use std::time::{Duration, Instant};

async fn slow_add(a: u32, b: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    a + b
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let x = slow_add(1, 2).await;
    let y = slow_add(x, 3).await;
    println!("{y} after {:?}", start.elapsed());
}