use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Outcome {
    Response { status: u16, latency: Duration },
    Error { kind: String, latency: Duration },
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub total: usize,
    pub errors: usize,
    pub p50: Option<Duration>,
    pub p95: Option<Duration>,
    pub p99: Option<Duration>,
    pub statuses: BTreeMap<u16, usize>,
}

fn percentile(sorted: &[Duration], p: f64) -> Option<Duration> {
    if sorted.is_empty() { return None; }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    Some(sorted[rank.clamp(1, sorted.len()) - 1])
}

pub fn summarize(outcomes: &[Outcome]) -> Summary {
    let mut lat = Vec::new();
    let mut statuses = BTreeMap::new();
    let mut errors = 0;
    for o in outcomes {
        match o {
            Outcome::Response { status, latency } => {
                lat.push(*latency);
                *statuses.entry(*status).or_insert(0) += 1;
            }
            Outcome::Error { .. } => errors += 1,
        }
    }
    lat.sort();
    Summary { total: outcomes.len(), errors, p50: percentile(&lat, 50.0), p95: percentile(&lat, 95.0), p99: percentile(&lat, 99.0), statuses }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ok(ms: u64) -> Outcome { Outcome::Response { status: 200, latency: Duration::from_millis(ms) } }

    #[test]
    fn percentiles_of_1_to_100() {
        let outs: Vec<_> = (1..=100).map(ok).collect();
        let s = summarize(&outs);
        assert_eq!(s.p50, Some(Duration::from_millis(50)));
        assert_eq!(s.p95, Some(Duration::from_millis(95)));
        assert_eq!(s.p99, Some(Duration::from_millis(99)));
    }

    #[test]
    fn all_errors() {
        let outs = vec![Outcome::Error { kind: "timeout".into(), latency: Duration::from_secs(5) }];
        let s = summarize(&outs);
        assert_eq!((s.errors, s.p50), (1, None));
    }
}