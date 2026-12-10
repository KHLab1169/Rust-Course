use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;

async fn work(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} done")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b) = tokio::join!(work("a", 100), work("b", 100));
    println!("{a}, {b} in about {} ms", start.elapsed().as_millis() / 100 * 100);

    let (tx, mut rx) = mpsc::channel(8);
    let producer = tokio::spawn(async move {
        for i in 1..=3 {
            tx.send(i).await.unwrap();
            sleep(Duration::from_millis(10)).await;
        }
    }); // tx dropped when the task ends, closing the channel
    while let Some(v) = rx.recv().await {
        println!("got {v}");
    }
    producer.await.unwrap();
}