use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
struct Report {
    url: String,
    requests: usize,
    errors: usize,
    throughput_rps: f64,
    p50_ms: u64,
    p95_ms: u64,
    p99_ms: u64,
    statuses: BTreeMap<u16, usize>,
}

fn human(r: &Report) -> String {
    let mut s = format!("Target      {}\nRequests    {} ({} errors, {:.1}%)\nThroughput  {:.1} req/s\n", r.url, r.requests, r.errors, 100.0 * r.errors as f64 / r.requests as f64, r.throughput_rps);
    s += &format!("Latency     p50 {} ms | p95 {} ms | p99 {} ms\nStatuses   ", r.p50_ms, r.p95_ms, r.p99_ms);
    for (code, n) in &r.statuses {
        s += &format!(" {code}x{n}");
    }
    s
}

fn exit_code(r: &Report, max_p99_ms: Option<u64>) -> u8 {
    match max_p99_ms {
        Some(limit) if r.p99_ms > limit => 1,
        _ => 0,
    }
}

fn main() {
    let r = Report {
        url: "http://localhost:3000/health".into(),
        requests: 1000,
        errors: 4,
        throughput_rps: 812.4,
        p50_ms: 11,
        p95_ms: 38,
        p99_ms: 412,
        statuses: BTreeMap::from([(200, 990), (503, 6)]),
    };
    println!("{}\n", human(&r));
    println!("{}\n", serde_json::to_string(&r).unwrap());
    println!("--max-p99 300 -> exit code {}", exit_code(&r, Some(300)));
    println!("--max-p99 500 -> exit code {}", exit_code(&r, Some(500)));
}