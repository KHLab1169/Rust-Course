#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

/// The checks that are running. In your project, a JoinSet does this.
pub trait Running {
    /// Starts checking a URL; index is its place in the list.
    fn start(&mut self, index: usize, url: &str);
    /// How many started checks haven't been collected yet.
    fn in_flight(&self) -> usize;
    /// Waits for the next check to finish, in any order, or None when none is left.
    fn next_done(&mut self) -> impl Future<Output = Option<(usize, Status)>>;
}

/// Check every URL with at most `concurrency` checks in flight. Results come back in the order of `urls`.
pub async fn check_limited<R: Running>(running: &mut R, urls: Vec<String>, concurrency: usize) -> Vec<(String, Status)> {
    let mut done = Vec::new();
    for (index, url) in urls.iter().enumerate() {
        if concurrency == 0 {
            break;
        }
        while running.in_flight() >= concurrency {
            done.extend(running.next_done().await);
        }
        running.start(index, url);
    }
    while let Some(result) = running.next_done().await {
        done.push(result);
    }
    done.sort_by_key(|(index, _)| *index);
    urls.into_iter().zip(done.into_iter().map(|(_, status)| status)).collect()
}

/* The rest of your project, with tokio (src/lib.rs):

use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

/// Anything that can check one URL: real HTTP in the app, a fake in tests.
pub trait Checker: Send + Sync + 'static {
    fn check(&self, url: &str) -> impl Future<Output = Status> + Send;
}

pub struct Options {
    pub concurrency: usize,
    pub timeout: Duration,
}

struct Tasks<C> {
    checker: Arc<C>,
    timeout: Duration,
    set: JoinSet<(usize, Status)>,
}

impl<C: Checker> Running for Tasks<C> {
    fn start(&mut self, index: usize, url: &str) {
        let (checker, timeout, url) = (self.checker.clone(), self.timeout, url.to_string());
        self.set.spawn(async move {
            match tokio::time::timeout(timeout, checker.check(&url)).await {
                Ok(status) => (index, status),
                Err(_) => (index, Status::TimedOut),
            }
        });
    }
    fn in_flight(&self) -> usize {
        self.set.len()
    }
    async fn next_done(&mut self) -> Option<(usize, Status)> {
        self.set.join_next().await.map(|done| done.expect("a check panicked"))
    }
}

/// Check every URL with at most `opts.concurrency` checks in flight, each limited to `opts.timeout`.
pub async fn check_all<C: Checker>(checker: Arc<C>, urls: Vec<String>, opts: &Options) -> Vec<(String, Status)> {
    let mut tasks = Tasks { checker, timeout: opts.timeout, set: JoinSet::new() };
    check_limited(&mut tasks, urls, opts.concurrency).await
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
        async fn check(&self, url: &str) -> Status {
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

    fn opts(concurrency: usize) -> Options {
        Options { concurrency, timeout: Duration::from_millis(500) }
    }

    #[tokio::test(start_paused = true)]
    async fn the_peak_in_flight_is_the_limit() {
        let fake = Arc::new(Fake::default());
        let urls = (0..30).map(|i| format!("https://example.test/{i}")).collect();
        let results = check_all(fake.clone(), urls, &opts(4)).await;
        assert_eq!(results.len(), 30);
        assert_eq!(fake.peak.load(Ordering::SeqCst), 4);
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
*/
