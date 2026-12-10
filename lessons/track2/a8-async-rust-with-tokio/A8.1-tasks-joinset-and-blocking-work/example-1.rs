use std::time::Duration;
use tokio::task::{self, JoinSet};
use tokio::time::sleep;

async fn fetch(url: &'static str) -> Result<(String, usize), String> {
    let ms = url.len() as u64 * 5;
    sleep(Duration::from_millis(ms)).await;
    if url.contains("bad") {
        return Err(format!("{url}: connection refused"));
    }
    Ok((url.to_string(), url.len() * 100))
}

fn expensive_checksum(data: &[u8], rounds: u32) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for _ in 0..rounds {
        for b in data {
            h = (h ^ *b as u64).wrapping_mul(1099511628211);
        }
    }
    h
}

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for url in ["a.io", "bad.example", "longer-site.example", "bee.io"] {
        set.spawn(fetch(url));
    }
    let mut ok = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined.expect("task panicked") {
            Ok((url, bytes)) => ok.push(format!("{url} ({bytes} B)")),
            Err(e) => println!("error: {e}"),
        }
    }
    println!("finished, in completion order: {ok:?}");

    let data = vec![7u8; 100_000];
    let ticker = tokio::spawn(async {
        let mut ticks = 0;
        for _ in 0..5 {
            sleep(Duration::from_millis(2)).await;
            ticks += 1;
        }
        ticks
    });
    let checksum = task::spawn_blocking(move || expensive_checksum(&data, 30)).await.unwrap();
    println!("checksum {checksum:x}; the ticker task also finished: {} ticks", ticker.await.unwrap());
}