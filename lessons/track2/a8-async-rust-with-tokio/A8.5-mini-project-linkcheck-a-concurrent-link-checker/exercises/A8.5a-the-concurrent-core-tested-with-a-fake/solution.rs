use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

/// Anything that can check one URL: real HTTP in the app, a fake in tests.
pub trait Checker: Send + Sync + 'static {
    fn check(&self, url: &str) -> impl Future<Output = Status> + Send;
}

pub struct Options {
    pub concurrency: usize,
    pub timeout: Duration,
}

/// Check every URL with at most `concurrency` checks in flight, each limited to `timeout`.
/// Results come back in the order of `urls`.
pub async fn check_all<C: Checker>(checker: Arc<C>, urls: Vec<String>, opts: &Options) -> Vec<(String, Status)> {
    let permits = Arc::new(Semaphore::new(opts.concurrency.max(1)));
    let mut set = JoinSet::new();
    for (i, url) in urls.into_iter().enumerate() {
        let (checker, permits, timeout) = (checker.clone(), permits.clone(), opts.timeout);
        set.spawn(async move {
            let _permit = permits.acquire_owned().await.expect("semaphore closed");
            let status = match tokio::time::timeout(timeout, checker.check(&url)).await {
                Ok(status) => status,
                Err(_) => Status::TimedOut,
            };
            (i, url, status)
        });
    }
    let mut results = Vec::new();
    while let Some(done) = set.join_next().await {
        results.push(done.expect("a check panicked"));
    }
    results.sort_by_key(|(i, _, _)| *i);
    results.into_iter().map(|(_, url, status)| (url, status)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct Fake {
        current: AtomicUsize,
        peak: AtomicUsize,
    }

    impl Checker for Fake {
        fn check(&self, url: &str) -> impl Future<Output = Status> + Send {
            let url = url.to_string();
            async move {
                let now = self.current.fetch_add(1, Ordering::SeqCst) + 1;
                self.peak.fetch_max(now, Ordering::SeqCst);
                let status = if url.contains("slow") {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    Status::Ok(200)
                } else {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    if url.contains("missing") { Status::Broken(404) } else { Status::Ok(200) }
                };
                self.current.fetch_sub(1, Ordering::SeqCst);
                status
            }
        }
    }

    fn opts(concurrency: usize) -> Options {
        Options { concurrency, timeout: Duration::from_millis(500) }
    }

    #[tokio::test(start_paused = true)]
    async fn never_more_than_the_limit_in_flight() {
        let fake = Arc::new(Fake::default());
        let urls = (0..30).map(|i| format!("https://example.test/{i}")).collect();
        let results = check_all(fake.clone(), urls, &opts(4)).await;
        assert_eq!(results.len(), 30);
        assert!(fake.peak.load(Ordering::SeqCst) <= 4);
        assert_eq!(fake.peak.load(Ordering::SeqCst), 4, "the limit is actually used");
    }

    #[tokio::test(start_paused = true)]
    async fn results_keep_the_input_order() {
        let urls = vec!["https://a.test/missing".to_string(), "https://b.test/".to_string()];
        let results = check_all(Arc::new(Fake::default()), urls, &opts(2)).await;
        assert_eq!(results[0], ("https://a.test/missing".to_string(), Status::Broken(404)));
        assert_eq!(results[1].1, Status::Ok(200));
    }

    #[tokio::test(start_paused = true)]
    async fn slow_checks_time_out() {
        let urls = vec!["https://slow.test/".to_string()];
        let results = check_all(Arc::new(Fake::default()), urls, &opts(1)).await;
        assert_eq!(results[0].1, Status::TimedOut);
    }
}