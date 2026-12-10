use std::time::Instant;

fn synthetic(n: usize) -> Vec<String> {
    (0..n)
        .map(|i| {
            if i % 50 == 0 {
                format!("Nov  4 06:{:02}:{:02} web sshd[{i}]: Failed password for root from 203.0.113.{} port 5{i} ssh2", (i / 60) % 60, i % 60, i % 7)
            } else {
                format!("Nov  4 06:{:02}:{:02} web CRON[{i}]: pam_unix(cron:session): session closed for user root", (i / 60) % 60, i % 60)
            }
        })
        .collect()
}

fn main() {
    let lines = synthetic(1_000_000);
    let start = Instant::now();
    let mut failures = 0usize;
    for l in &lines {
        // stand-in for parse(l) + detector.observe(..)
        if l.contains("sshd[") && l.contains("Failed password") {
            failures += 1;
        }
    }
    let secs = start.elapsed().as_secs_f64();
    println!("{failures} failures in {} lines: {:.0} lines/s", lines.len(), lines.len() as f64 / secs);
}