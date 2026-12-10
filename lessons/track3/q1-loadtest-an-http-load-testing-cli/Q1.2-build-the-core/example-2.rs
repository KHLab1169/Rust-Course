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
            Outcome::Response { status, latency } => { lat.push(*latency); *statuses.entry(*status).or_insert(0) += 1; }
            Outcome::Error { .. } => errors += 1,
        }
    }
    lat.sort();
    Summary { total: outcomes.len(), errors, p50: percentile(&lat, 50.0), p99: percentile(&lat, 99.0), statuses }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ok(ms: u64) -> Outcome { Outcome::Response { status: 200, latency: Duration::from_millis(ms) } }

    #[test]
    fn empty_run_has_no_percentiles() {
        let s = summarize(&[]);
        assert_eq!((s.total, s.p50, s.p99), (0, None, None));
    }

    #[test]
    fn all_errors() {
        let e = Outcome::Error { kind: "refused".into(), latency: Duration::ZERO };
        let s = summarize(&[e.clone(), e]);
        assert_eq!((s.errors, s.p50), (2, None));
        assert!(s.statuses.is_empty());
    }

    #[test]
    fn single_request_is_every_percentile() {
        let s = summarize(&[ok(42)]);
        assert_eq!((s.p50, s.p99), (Some(Duration::from_millis(42)), Some(Duration::from_millis(42))));
    }

    #[test]
    fn nearest_rank_on_a_hundred_values() {
        let outcomes: Vec<Outcome> = (1..=100).rev().map(ok).collect();      // unsorted input
        let s = summarize(&outcomes);
        assert_eq!((s.p50, s.p99), (Some(Duration::from_millis(50)), Some(Duration::from_millis(99))));
    }

    #[test]
    fn statuses_are_counted_in_order() {
        let mixed = [Outcome::Response { status: 503, latency: Duration::ZERO }, ok(1), ok(2)];
        let s = summarize(&mixed);
        assert_eq!(s.statuses.into_iter().collect::<Vec<_>>(), vec![(200, 2), (503, 1)]);
    }
}