use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::{oneshot, watch, Semaphore};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let limit = Arc::new(Semaphore::new(2));
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..6 {
        let (limit, active, peak) = (limit.clone(), active.clone(), peak.clone());
        handles.push(tokio::spawn(async move {
            let _permit = limit.acquire().await.unwrap();
            let now = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(20)).await;          // "call the API"
            active.fetch_sub(1, Ordering::SeqCst);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    println!("6 calls, never more than {} at once", peak.load(Ordering::SeqCst));

    let (reply_tx, reply_rx) = oneshot::channel();
    tokio::spawn(async move {
        let _ = reply_tx.send(format!("price for teapot: {}", 2499));
    });
    println!("oneshot reply: {}", reply_rx.await.unwrap());

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let mut workers = Vec::new();
    for id in 1..=3 {
        let mut rx = shutdown_rx.clone();
        workers.push(tokio::spawn(async move {
            let mut jobs = 0;
            loop {
                tokio::select! {
                    _ = rx.changed() => break,                 // shutdown requested
                    _ = sleep(Duration::from_millis(5)) => jobs += 1,
                }
            }
            format!("worker {id} stopped cleanly")
        }));
    }
    sleep(Duration::from_millis(30)).await;
    shutdown_tx.send(true).unwrap();                          // real servers: after tokio::signal::ctrl_c()
    for w in workers {
        println!("{}", w.await.unwrap());
    }
}