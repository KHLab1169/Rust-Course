use std::time::Duration;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);
    for id in 1..=5u64 {
        let tx = tx.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50 * (5 - id))).await;
            tx.send(format!("task {id}")).await.unwrap();
        });
    }
    drop(tx);
    let mut arrived = Vec::new();
    while let Some(msg) = rx.recv().await {
        arrived.push(msg);
    }
    println!("{arrived:?}");
}