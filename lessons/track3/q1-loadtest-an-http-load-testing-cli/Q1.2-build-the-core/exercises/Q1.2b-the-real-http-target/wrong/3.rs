use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

/// What went wrong with a request. reqwest::Error has both methods.
pub trait Failure {
    fn is_timeout(&self) -> bool;
    fn is_connect(&self) -> bool;
}

/// Turn the result of one request into an Outcome: Ok holds the status code of the reply.
pub fn outcome<F: Failure>(result: Result<u16, F>, latency: Duration) -> Outcome {
    match result {
        Ok(status) if status < 400 => Outcome::Response { status, latency },
        Ok(_) => Outcome::Error { kind: "other".into(), latency },
        Err(failure) => {
            let kind = if failure.is_timeout() {
                "timeout"
            } else if failure.is_connect() {
                "connect"
            } else {
                "other"
            };
            Outcome::Error { kind: kind.into(), latency }
        }
    }
}

/* The rest of your project, with reqwest and tokio (src/main.rs):

use std::future::Future;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

pub trait Target {
    fn hit(&self) -> impl Future<Output = Outcome> + Send;
}

pub struct HttpTarget {
    client: reqwest::Client,
    url: String,
}

impl HttpTarget {
    pub fn new(url: &str, timeout: Duration) -> reqwest::Result<Self> {
        let client = reqwest::Client::builder().timeout(timeout).build()?;
        Ok(HttpTarget { client, url: url.to_string() })
    }
}

impl Target for HttpTarget {
    async fn hit(&self) -> Outcome {
        let start = Instant::now();
        match self.client.get(&self.url).send().await {
            Ok(resp) => Outcome::Response { status: resp.status().as_u16(), latency: start.elapsed() },
            Err(e) => {
                let kind = if e.is_timeout() { "timeout" } else if e.is_connect() { "connect" } else { "other" };
                Outcome::Error { kind: kind.into(), latency: start.elapsed() }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let t = HttpTarget::new("http://127.0.0.1:9/", Duration::from_secs(2)).unwrap();
    println!("{:?}", t.hit().await); // nothing listens on port 9: a connect error
}
*/
