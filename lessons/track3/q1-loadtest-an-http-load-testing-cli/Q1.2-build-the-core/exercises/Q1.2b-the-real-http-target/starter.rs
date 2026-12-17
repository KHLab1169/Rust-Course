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
    todo!()
}
