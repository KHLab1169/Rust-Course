use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Debug, Clone)]
enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

trait Target: Send + Sync + 'static {
    fn hit(&self, n: usize) -> impl std::future::Future<Output = Result<u16, String>> + Send;
}

struct FakeTarget { in_flight: AtomicUsize, peak: AtomicUsize }

impl Target for FakeTarget {
    async fn hit(&self, n: usize) -> Result<u16, String> {
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(20)).await;
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        match n % 25 {
            0 => Err("timeout".into()),
            7 => Ok(503),
            _ => Ok(200),
        }
    }
}

async fn run<T: Target>(target: Arc<T>, requests: usize, concurrency: usize) -> (Vec<Outcome>, Duration) {
    let limit = Arc::new(Semaphore::new(concurrency));
    let started = Instant::now();
    let mut set = JoinSet::new();
    for n in 0..requests {
        let (target, limit) = (Arc::clone(&target), Arc::clone(&limit));
        set.spawn(async move {
            let _permit = limit.acquire_owned().await.unwrap();
            let t0 = Instant::now();
            match target.hit(n).await {
                Ok(status) => Outcome::Response { status, latency: t0.elapsed() },
                Err(kind) => Outcome::Error { kind, latency: t0.elapsed() },
            }
        });
    }
    let mut outcomes = Vec::with_capacity(requests);
    while let Some(o) = set.join_next().await {
        outcomes.push(o.expect("request task panicked"));
    }
    (outcomes, started.elapsed())
}

#[tokio::main]
async fn main() {
    let target = Arc::new(FakeTarget { in_flight: AtomicUsize::new(0), peak: AtomicUsize::new(0) });
    let (outcomes, wall) = run(Arc::clone(&target), 200, 10).await;
    let errors = outcomes.iter().filter(|o| matches!(o, Outcome::Error { .. })).count();
    let s503 = outcomes.iter().filter(|o| matches!(o, Outcome::Response { status: 503, .. })).count();
    println!("completed {} requests: {errors} errors, {s503} responses with status 503", outcomes.len());
    println!("peak concurrency: {} (limit 10)", target.peak.load(Ordering::SeqCst));
    let ideal = Duration::from_millis(200 / 10 * 20);
    println!("wall time close to 200/10 x 20 ms = {} ms: {}", ideal.as_millis(), wall >= ideal && wall < ideal * 3);
    println!("throughput above 150 req/s: {}", 200.0 / wall.as_secs_f64() > 150.0);
}