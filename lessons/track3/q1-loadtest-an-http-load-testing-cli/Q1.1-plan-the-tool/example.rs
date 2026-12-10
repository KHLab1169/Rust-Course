use std::time::Duration;

/// One finished request.
#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

/// What the user asked for.
#[derive(Debug)]
pub struct Plan {
    pub url: String,
    pub requests: usize,
    pub concurrency: usize,
    pub timeout: Duration,
}

/// Anything that can perform one request: real HTTP in the app, a fake in tests.
pub trait Target {
    fn hit(&self) -> impl std::future::Future<Output = Outcome> + Send;
}

fn main() {
    let plan = Plan { url: "http://localhost:3000/health".into(), requests: 1000, concurrency: 50, timeout: Duration::from_secs(5) };
    println!("{plan:?}");
    let sample = Outcome::Response { status: 200, latency: Duration::from_millis(12) };
    println!("{sample:?}");
}