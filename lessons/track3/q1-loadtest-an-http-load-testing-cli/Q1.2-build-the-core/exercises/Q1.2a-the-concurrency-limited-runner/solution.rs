use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

/// One request, sent and waited for on the calling thread. In your project, Target::hit is async.
pub trait BlockingTarget {
    fn hit(&self) -> Outcome;
}

/// Send `requests` requests with `concurrency` worker threads, each sending its next request as soon as
/// its last one has finished.
pub fn run_blocking<T: BlockingTarget + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> {
    let workers = concurrency.max(1);
    let next = AtomicUsize::new(0);
    let outcomes = Mutex::new(Vec::with_capacity(requests));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                // fetch_add hands each request number to one worker only
                while next.fetch_add(1, Ordering::SeqCst) < requests {
                    let outcome = target.hit();
                    outcomes.lock().unwrap().push(outcome);
                }
            });
        }
    });
    outcomes.into_inner().unwrap()
}

/* The rest of your project, with futures and tokio (src/lib.rs and its test):

use futures::stream::{self, StreamExt};
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

pub trait Target {
    fn hit(&self) -> impl Future<Output = Outcome> + Send;
}

pub async fn run<T: Target + Sync>(target: &T, requests: usize, concurrency: usize) -> Vec<Outcome> {
    stream::iter(0..requests)
        .map(|_| target.hit())
        .buffer_unordered(concurrency.max(1))
        .collect()
        .await
}

struct FakeTarget { current: AtomicUsize, peak: AtomicUsize }

impl Target for FakeTarget {
    async fn hit(&self) -> Outcome {
        let start = Instant::now();
        let now = self.current.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(10)).await;
        self.current.fetch_sub(1, Ordering::SeqCst);
        Outcome::Response { status: 200, latency: start.elapsed() }
    }
}

#[tokio::main]
async fn main() {
    let t = FakeTarget { current: AtomicUsize::new(0), peak: AtomicUsize::new(0) };
    let start = Instant::now();
    let outs = run(&t, 100, 10).await;
    println!("{} outcomes in {:?}, peak {}", outs.len(), start.elapsed(), t.peak.load(Ordering::SeqCst));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn respects_concurrency() {
        let t = FakeTarget { current: AtomicUsize::new(0), peak: AtomicUsize::new(0) };
        let outs = run(&t, 50, 5).await;
        assert_eq!(outs.len(), 50);
        assert!(t.peak.load(Ordering::SeqCst) <= 5);
    }
}
*/
