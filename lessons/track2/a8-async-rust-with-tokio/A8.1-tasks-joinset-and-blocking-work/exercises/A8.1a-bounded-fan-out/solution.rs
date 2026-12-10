use std::time::Duration;
use tokio::task::JoinSet;

async fn run_bounded(jobs: u64, limit: usize) -> (Vec<u64>, usize) {
    let mut set = JoinSet::new();
    let mut results = Vec::new();
    let mut peak = 0;
    for id in 0..jobs {
        while set.len() >= limit {
            results.push(set.join_next().await.unwrap().unwrap());
        }
        set.spawn(async move {
            tokio::time::sleep(Duration::from_millis(2)).await;
            id * id
        });
        peak = peak.max(set.len());
    }
    while let Some(r) = set.join_next().await {
        results.push(r.unwrap());
    }
    results.sort();
    (results, peak)
}

#[tokio::main]
async fn main() {
    let (r, peak) = run_bounded(50, 5).await;
    println!("{} results, peak concurrency {peak}", r.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn respects_limit() {
        let (r, peak) = run_bounded(20, 3).await;
        assert_eq!(r.len(), 20);
        assert!(peak <= 3);
        assert_eq!(r[19], 19 * 19);
    }
}