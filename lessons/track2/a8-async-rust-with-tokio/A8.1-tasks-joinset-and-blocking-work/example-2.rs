use std::time::{Duration, Instant};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start = Instant::now();
    let heartbeat = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(10)).await;
        start.elapsed().as_millis()
    });
    std::thread::sleep(Duration::from_millis(200));          // BLOCKS the only runtime thread
    let late = heartbeat.await.unwrap();
    println!("a 10 ms timer fired after at least 200 ms: {}", late >= 200);
}