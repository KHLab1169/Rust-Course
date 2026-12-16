/// What run_bounded needs from a set of running jobs. In your project, a JoinSet does this.
pub trait Jobs {
    /// Starts the job with this id.
    fn spawn(&mut self, id: u64);
    /// How many started jobs haven't been collected yet.
    fn running(&self) -> usize;
    /// Waits for the next job to finish and returns its result, or None when no job is left.
    fn join_next(&mut self) -> impl Future<Output = Option<u64>>;
}

pub async fn run_bounded<J: Jobs>(set: &mut J, jobs: u64, limit: usize) -> Vec<u64> {
    let mut results = Vec::new();
    for id in 0..jobs {
        set.spawn(id);
        if set.running() == limit {
            results.extend(set.join_next().await);
            results.extend(set.join_next().await);
            break;
        }
    }
    while let Some(result) = set.join_next().await {
        results.push(result);
    }
    results
}

/* The rest of your project, with tokio:

use std::time::Duration;
use tokio::task::JoinSet;

#[derive(Default)]
struct Sleepers {
    set: JoinSet<u64>,
    peak: usize,
}

impl Jobs for Sleepers {
    fn spawn(&mut self, id: u64) {
        self.set.spawn(async move {
            tokio::time::sleep(Duration::from_millis(2)).await;
            id * id
        });
        self.peak = self.peak.max(self.set.len());
    }
    fn running(&self) -> usize {
        self.set.len()
    }
    async fn join_next(&mut self) -> Option<u64> {
        self.set.join_next().await.map(|result| result.expect("a job panicked"))
    }
}

#[tokio::main]
async fn main() {
    let mut jobs = Sleepers::default();
    let results = run_bounded(&mut jobs, 50, 5).await;
    println!("{} results, peak concurrency {}", results.len(), jobs.peak);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn respects_limit() {
        let mut jobs = Sleepers::default();
        let mut results = run_bounded(&mut jobs, 20, 3).await;
        results.sort();
        assert_eq!((results.len(), results[19]), (20, 19 * 19));
        assert_eq!(jobs.peak, 3);
    }
}
*/
