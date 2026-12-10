use std::time::Duration;

#[derive(Debug)]
pub struct Plan {
    pub url: String,
    pub requests: usize,
    pub concurrency: usize,
    pub timeout: Duration,
}

#[derive(Debug, PartialEq)]
pub enum PlanError {
    NoRequests,
    TooConcurrent { concurrency: usize, requests: usize },
    BadUrl(String),
    TimeoutTooShort,
}

impl Plan {
    pub fn validate(self) -> Result<Plan, PlanError> {
        if self.requests == 0 {
            return Err(PlanError::NoRequests);
        }
        if self.concurrency == 0 || self.concurrency > self.requests {
            return Err(PlanError::TooConcurrent { concurrency: self.concurrency, requests: self.requests });
        }
        if !(self.url.starts_with("http://") || self.url.starts_with("https://")) {
            return Err(PlanError::BadUrl(self.url));
        }
        if self.timeout < Duration::from_millis(10) {
            return Err(PlanError::TimeoutTooShort);
        }
        Ok(self)
    }
}

fn main() {
    let plans = [
        Plan { url: "http://localhost:3000/health".into(), requests: 1000, concurrency: 50, timeout: Duration::from_secs(5) },
        Plan { url: "http://localhost:3000".into(), requests: 10, concurrency: 50, timeout: Duration::from_secs(5) },
        Plan { url: "localhost:3000".into(), requests: 10, concurrency: 2, timeout: Duration::from_secs(5) },
        Plan { url: "https://example.test".into(), requests: 0, concurrency: 1, timeout: Duration::from_secs(1) },
    ];
    for p in plans {
        match p.validate() {
            Ok(plan) => println!("ok: {} x{} at concurrency {}", plan.url, plan.requests, plan.concurrency),
            Err(e) => println!("rejected: {e:?}"),
        }
    }
}