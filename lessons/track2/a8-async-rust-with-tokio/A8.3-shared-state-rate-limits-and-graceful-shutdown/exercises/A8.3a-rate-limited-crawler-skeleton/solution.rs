use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

async fn crawl(urls: usize, limit: usize) -> usize {
    let permits = Arc::new(Semaphore::new(limit));
    let current = Arc::new(AtomicUsize::new(0));
    let max = Arc::new(AtomicUsize::new(0));
    let mut set = JoinSet::new();
    for _ in 0..urls {
        let permit = permits.clone().acquire_owned().await.unwrap();
        let (current, max) = (Arc::clone(&current), Arc::clone(&max));
        set.spawn(async move {
            let now = current.fetch_add(1, Ordering::SeqCst) + 1;
            max.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(5)).await;
            current.fetch_sub(1, Ordering::SeqCst);
            drop(permit);
        });
    }
    while set.join_next().await.is_some() {}
    max.load(Ordering::SeqCst)
}

#[tokio::main]
async fn main() {
    println!("peak concurrency {}", crawl(20, 3).await);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn never_exceeds() {
        assert!(crawl(30, 3).await <= 3);
    }
}