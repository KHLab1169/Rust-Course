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
    todo!()
}
