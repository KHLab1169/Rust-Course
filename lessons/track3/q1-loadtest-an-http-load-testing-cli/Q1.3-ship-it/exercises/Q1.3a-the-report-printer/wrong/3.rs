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
    let rps = s.total as f64 / elapsed.as_secs_f64().max(1e-9);
    let codes: Vec<String> = s.statuses.iter().map(|(c, n)| format!("{c} x {n}")).collect();
    format!(
        "Requests:     {} ({} ok, {} errors)   Duration: {:.2} s   Throughput: {:.0} req/s\nLatency:      p50 {}   p95 {}   p99 {}\nStatus codes: {}",
        s.total,
        s.total - s.errors,
        s.errors,
        elapsed.as_secs_f64(),
        rps,
        ms(s.p50),
        ms(s.p95),
        ms(s.p99),
        codes.join(", ")
    )
}

fn ms(d: Option<Duration>) -> String {
    d.map(|d| format!("{} ms", d.subsec_millis())).unwrap_or_else(|| "n/a".into())
}

/* The rest of your project, with serde and serde_json (render_json and the test):

use serde::Serialize;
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

fn ms(d: Option<Duration>) -> String {
    d.map(|d| format!("{} ms", d.as_millis())).unwrap_or_else(|| "n/a".into())
}

pub fn render(s: &Summary, elapsed: Duration) -> String {
    let rps = s.total as f64 / elapsed.as_secs_f64().max(1e-9);
    let codes: Vec<String> = s.statuses.iter().map(|(c, n)| format!("{c} x {n}")).collect();
    format!(
        "Requests:     {} ({} ok, {} errors)   Duration: {:.2} s   Throughput: {:.0} req/s\nLatency:      p50 {}   p95 {}   p99 {}\nStatus codes: {}",
        s.total, s.total - s.errors, s.errors, elapsed.as_secs_f64(), rps, ms(s.p50), ms(s.p95), ms(s.p99), codes.join(", ")
    )
}

#[derive(Serialize)]
struct JsonReport { total: usize, errors: usize, p50_ms: Option<u128>, p95_ms: Option<u128>, p99_ms: Option<u128>, statuses: BTreeMap<u16, usize> }

pub fn render_json(s: &Summary) -> String {
    let r = JsonReport {
        total: s.total,
        errors: s.errors,
        p50_ms: s.p50.map(|d| d.as_millis()),
        p95_ms: s.p95.map(|d| d.as_millis()),
        p99_ms: s.p99.map(|d| d.as_millis()),
        statuses: s.statuses.clone(),
    };
    serde_json::to_string_pretty(&r).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn human_report() {
        let s = Summary { total: 4, errors: 1, p50: Some(Duration::from_millis(20)), p95: Some(Duration::from_millis(40)), p99: Some(Duration::from_millis(40)), statuses: BTreeMap::from([(200, 3)]) };
        let out = render(&s, Duration::from_secs(2));
        assert!(out.contains("4 (3 ok, 1 errors)"));
        assert!(out.contains("Throughput: 2 req/s"));
        assert!(out.contains("p95 40 ms"));
        assert!(render_json(&s).contains("\"p50_ms\": 20"));
    }
}
*/
