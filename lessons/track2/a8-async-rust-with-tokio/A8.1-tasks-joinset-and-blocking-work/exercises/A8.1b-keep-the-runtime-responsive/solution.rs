use std::time::{Duration, Instant};

fn slow_work() -> u64 {
    let start = Instant::now();
    let mut x = 0u64;
    while start.elapsed() < Duration::from_millis(100) {
        x = x.wrapping_add(1);
    }
    x
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let ticker = tokio::spawn(async {
        let mut tick = tokio::time::interval(Duration::from_millis(10));
        for i in 0..15 {
            tick.tick().await;
            println!("tick {i}");
        }
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    println!("-- blocking inline (ticks freeze) --");
    slow_work();
    println!("-- spawn_blocking (ticks continue) --");
    tokio::task::spawn_blocking(slow_work).await.unwrap();
    ticker.await.unwrap();
}