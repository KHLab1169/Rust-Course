use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{sleep, Instant};

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} ({ms} ms)")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(fetch("weather", 80), fetch("news", 50), fetch("rates", 60));
    println!("join!: {a}, {b}, {c}");
    println!("concurrent: about {} ms, not 190", start.elapsed().as_millis() / 40 * 40);

    let handles: Vec<_> = (1..=3).map(|i| tokio::spawn(async move { i * 10 })).collect();
    let mut total = 0;
    for h in handles {
        total += h.await.unwrap();
    }
    println!("spawned tasks summed to {total}");

    let (tx, mut rx) = mpsc::channel::<String>(2);
    for worker in ["A", "B"] {
        let tx = tx.clone();
        tokio::spawn(async move {
            for n in 1..=2 {
                tx.send(format!("{worker}{n}")).await.unwrap();
            }
        });
    }
    drop(tx);
    let mut received = Vec::new();
    while let Some(msg) = rx.recv().await {
        received.push(msg);
    }
    received.sort();
    println!("channel delivered {received:?}");
}