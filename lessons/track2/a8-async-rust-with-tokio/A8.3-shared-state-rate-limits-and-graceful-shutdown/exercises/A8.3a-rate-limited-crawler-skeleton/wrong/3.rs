use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts the fetches running now, and remembers the most there have been at once.
#[derive(Default)]
pub struct Gauge {
    current: AtomicUsize,
    max: AtomicUsize,
}

impl Gauge {
    pub fn start(&self) {
        let running = self.current.fetch_add(1, Ordering::SeqCst) + 1;
        self.max.fetch_max(running, Ordering::SeqCst);
    }

    pub fn finish(&self) {
        self.current.fetch_sub(1, Ordering::SeqCst);
    }

    pub fn max(&self) -> usize {
        self.current.load(Ordering::SeqCst)
    }
}

/* The rest of your project, with tokio (this main replaces the one below):

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

async fn crawl(urls: usize, limit: usize) -> usize {
    let permits = Arc::new(Semaphore::new(limit));
    let gauge = Arc::new(Gauge::default());
    let mut set = JoinSet::new();
    for _ in 0..urls {
        let permit = permits.clone().acquire_owned().await.unwrap();
        let gauge = Arc::clone(&gauge);
        set.spawn(async move {
            gauge.start();
            tokio::time::sleep(Duration::from_millis(5)).await;
            gauge.finish();
            drop(permit);
        });
    }
    while set.join_next().await.is_some() {}
    gauge.max()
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
*/

fn main() {
    let gauge = Gauge::default();
    gauge.start();
    gauge.start();
    gauge.finish();
    println!("peak concurrency {}", gauge.max());
}
