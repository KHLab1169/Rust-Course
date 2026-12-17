use std::collections::BTreeMap;
use std::time::Duration;

pub struct Summary {
    pub total: usize,
    pub errors: usize,
    pub p50: Option<Duration>,
    pub p95: Option<Duration>,
    pub p99: Option<Duration>,
    pub statuses: BTreeMap<u16, usize>,
}

/// The three-line report for people, as in the README.
pub fn render(s: &Summary, elapsed: Duration) -> String {
    todo!()
}
