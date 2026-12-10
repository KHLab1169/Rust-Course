use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{watch, Semaphore};

#[tokio::main]
async fn main() {
    let permits = Arc::new(Semaphore::new(2));          // at most two calls in flight
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let mut handles = Vec::new();

    for id in 0..4 {
        let permits = Arc::clone(&permits);
        let mut stop = shutdown_rx.clone();
        handles.push(tokio::spawn(async move {
            let mut done = 0;
            loop {
                tokio::select! {
                    _ = stop.changed() => break,         // shutdown requested
                    permit = permits.acquire() => {
                        let _permit = permit.unwrap();   // released when dropped
                        tokio::time::sleep(Duration::from_millis(20)).await;
                        done += 1;
                    }
                }
            }
            (id, done)
        }));
    }

    tokio::time::sleep(Duration::from_millis(110)).await; // in a real app: tokio::signal::ctrl_c().await
    shutdown_tx.send(true).unwrap();
    let mut total = 0;
    for h in handles { total += h.await.unwrap().1; }
    println!("finished cleanly after about {total} calls (at most 2 at a time)");
}