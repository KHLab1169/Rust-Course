use std::time::Duration;
use futures::stream::{self, StreamExt};

#[tokio::main]
async fn main() {
    let ticks = stream::unfold(0u32, |n| async move {
        tokio::time::sleep(Duration::from_millis(5)).await;     // each item arrives after a wait
        Some((n, n + 1))
    });
    let evens: Vec<String> = ticks
        .filter(|n| std::future::ready(n % 2 == 0))
        .map(|n| format!("tick {n}"))
        .take(4)
        .collect()
        .await;
    println!("{evens:?}");

    let mut words = stream::iter(["async", "streams", "are", "iterators", "over", "time"]);
    let mut lengths = Vec::new();
    while let Some(w) = words.next().await {
        lengths.push(w.len());
    }
    println!("lengths: {lengths:?}");
}