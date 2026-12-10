use std::time::Duration;
use tokio::task::JoinSet;

async fn fetch(id: u32) -> (u32, usize) {
    tokio::time::sleep(Duration::from_millis(10 * (5 - id as u64))).await;
    (id, id as usize * 100)
}

fn expensive_checksum(data: &[u8]) -> u64 {
    data.iter().fold(0u64, |h, &b| h.wrapping_mul(31).wrapping_add(b as u64))
}

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for id in 1..=4 {
        set.spawn(fetch(id));
    }
    while let Some(res) = set.join_next().await {   // results in completion order
        let (id, size) = res.unwrap();
        println!("fetched {id}: {size} bytes");
    }

    let data = vec![7u8; 1_000_000];
    let sum = tokio::task::spawn_blocking(move || expensive_checksum(&data)).await.unwrap();
    println!("checksum computed off the async threads: {}", sum != 0);
}