use futures::future::join_all;
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn job(id: u64) -> u64 {
    sleep(Duration::from_millis(20 * id)).await;
    id * 10
}

#[tokio::main]
async fn main() {
    let results = join_all((1..=4).map(job)).await;
    println!("all: {results:?}");

    tokio::select! {
        v = job(3) => println!("job 3 won with {v}"),
        v = job(1) => println!("job 1 won with {v}"),
    }

    match timeout(Duration::from_millis(30), job(5)).await {
        Ok(v) => println!("finished: {v}"),
        Err(_) => println!("job 5 timed out"),
    }

    for i in 0..3 {
        // in a long CPU loop, let other tasks run now and then
        tokio::task::yield_now().await;
        println!("step {i}");
    }
}